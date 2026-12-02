use encoding_rs::GBK;
use image::{
    DynamicImage, GrayImage, RgbaImage,
    imageops::{self, FilterType},
};
use zedbar::config::QrCode;
use zedbar::scanner::FinderRegion;
use zedbar::{DecoderConfig, Image, Scanner};

#[derive(Clone)]
pub struct GrayVariants {
    pub luma: GrayImage,
    pub max: GrayImage,
}

// [坑5] 日志门控：debug 构建输出 stderr，release 编译期直接消失
#[cfg(debug_assertions)]
macro_rules! debug_log {
    ($($arg:tt)*) => {
        eprintln!($($arg)*);
    };
}

/// 局部重试上限，防止复杂背景下 region 爆炸拖垮整个流程
const MAX_RETRY_REGIONS: usize = 8;

#[derive(serde::Serialize, Debug, Clone)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct ScanResult {
    pub text: String,
    pub format: String,
    pub points: Vec<Point>,
}

struct ScanOutcome {
    decoded: Vec<ScanResult>,
    finder_regions: Vec<FinderRegion>,
}

impl GrayVariants {
    /// 从 RGBA 生成两路投影。
    /// luma 走 image 官方实现，与旧版逐字节一致，便于 A/B 对比；
    /// max 取 max(R,G,B)，对彩色底/深色码的对比度更友好。
    pub fn from_rgba(rgba: &RgbaImage) -> Option<Self> {
        let (w, h) = (rgba.width(), rgba.height());
        let luma = imageops::grayscale(rgba);

        let mut max_bytes = Vec::with_capacity((w as usize) * (h as usize));
        for px in rgba.as_raw().chunks_exact(4) {
            // 截图 alpha 恒为 255，忽略透明度；若来源可能带透明，可在这里合成白底
            max_bytes.push(px[0].max(px[1]).max(px[2]));
        }
        let max = GrayImage::from_raw(w, h, max_bytes)?;

        Some(Self { luma, max })
    }

    pub fn width(&self) -> u32 {
        self.luma.width()
    }

    pub fn height(&self) -> u32 {
        self.luma.height()
    }

    /// 按矩形裁剪，返回同尺寸的双投影
    pub fn crop(&self, x: u32, y: u32, w: u32, h: u32) -> Option<Self> {
        let (iw, ih) = (self.width(), self.height());
        if x >= iw || y >= ih || w == 0 || h == 0 || x + w > iw || y + h > ih {
            return None;
        }
        let l = imageops::crop_imm(&self.luma, x, y, w, h).to_image();
        let m = imageops::crop_imm(&self.max, x, y, w, h).to_image();
        Some(Self { luma: l, max: m })
    }
}

/// 双投影识别入口：先 luma，失败再造 max
pub fn scan_variants(v: &GrayVariants) -> Result<Vec<ScanResult>, String> {
    // 第一路：luma —— 与旧版行为完全一致，绝大多数图在这里就结束
    if let Ok(res) = scan_gray_image(&v.luma) {
        return Ok(res);
    }

    // 第二路：max —— 专治「彩色底 + 深色码」「蓝紫系」这类 luma 塌陷场景
    if v.max.width() == v.luma.width() && v.max.height() == v.luma.height() {
        if let Ok(res) = scan_gray_image(&v.max) {
            eprintln!("ℹ️ luma 失败、max 投影命中，该样本建议留档用于调参");
            return Ok(res);
        }
    }

    Err("未识别到二维码".to_string())
}

#[tauri::command]
pub fn scan_qr_from_image_data(
    image_data: Vec<u8>,
    width: u32,
    height: u32,
) -> Result<Vec<ScanResult>, String> {
    let img = RgbaImage::from_raw(width, height, image_data)
        .ok_or_else(|| "图像数据格式不匹配".to_string())?;
    let variants = GrayVariants::from_rgba(&img).ok_or_else(|| "生成灰度投影失败".to_string())?;
    scan_variants(&variants)
}
/// 新入口：直接吃灰度数据（scan_region_from_screen 内部调用）
pub fn scan_qr_from_gray_data(
    image_data: Vec<u8>,
    width: u32,
    height: u32,
) -> Result<Vec<ScanResult>, String> {
    let gray_img = GrayImage::from_raw(width, height, image_data)
        .ok_or_else(|| "图像数据格式不匹配".to_string())?;
    scan_gray_image(&gray_img)
}

/// Otsu自动二值阈值，专门对付灰度漂移
fn otsu_threshold(img: &GrayImage) -> u8 {
    let mut hist = [0u32; 256];
    for &px in img.as_raw() {
        hist[px as usize] += 1;
    }

    let total_pixels = (img.width() * img.height()) as u64;
    let mut sum_total: u64 = 0;
    for i in 0..256 {
        sum_total += (i as u64) * hist[i] as u64;
    }

    let mut sum_b: u64 = 0;
    let mut w_b: u32 = 0;
    let mut max_between = 0f64;
    let mut best_t = 128u8;

    for t in 0..256 {
        w_b += hist[t];
        if w_b == 0 {
            continue;
        }

        let w_f = total_pixels - w_b as u64;
        if w_f == 0 {
            break;
        }

        sum_b += (t as u64) * hist[t] as u64;
        let mean_b = sum_b as f64 / w_b as f64;
        let mean_f = (sum_total - sum_b) as f64 / w_f as f64;
        let between = (mean_b - mean_f).powi(2) * (w_b as f64) * (w_f as f64);

        if between > max_between {
            max_between = between;
            best_t = t as u8;
        }
    }
    best_t
}

fn make_config(dx: u32, dy: u32) -> DecoderConfig {
    DecoderConfig::new()
        .enable(QrCode)
        .test_inverted(true)
        .retry_undecoded_regions(true)
        .scan_density(dx, dy)
}

/// [坑3] 按文本去重合并，所有策略统一走这里
fn merge_unique(dst: &mut Vec<ScanResult>, src: Vec<ScanResult>) {
    for res in src {
        if !dst.iter().any(|r| r.text == res.text) {
            dst.push(res);
        }
    }
}

/// 核心识别入口：全局粗筛 + 局部靶向重试 + 全密度补扫 + 全局兜底
pub fn scan_gray_image(gray_img: &GrayImage) -> Result<Vec<ScanResult>, String> {
    let width = gray_img.width();
    let height = gray_img.height();
    let min_dim = width.min(height);
    let (density_x, density_y) = if min_dim < 400 { (1, 1) } else { (2, 2) };

    let mut all_results: Vec<ScanResult> = Vec::new();

    // ================= 第一步：全局粗筛（原图，隔行采样） =================
    let pending_regions: Vec<FinderRegion> =
        match try_scan(gray_img, make_config(density_x, density_y)) {
            Some(outcome) => {
                merge_unique(&mut all_results, outcome.decoded);
                outcome.finder_regions
            }
            None => Vec::new(),
        };

    // ================= 第二步：局部靶向重试 =================
    if !pending_regions.is_empty() {
        let targeted = retry_regions_with_rqrr(gray_img, &pending_regions);
        merge_unique(&mut all_results, targeted);
    }

    // ================= 第二步半 [坑4]：仍无结果时全密度补扫 =================
    // 没定位信号说明隔行采样可能跳过了小码，同尺寸再扫一次远比 resize 便宜
    if all_results.is_empty() {
        if let Some(outcome) = try_scan(gray_img, make_config(1, 1)) {
            merge_unique(&mut all_results, outcome.decoded);
            if all_results.is_empty() && !outcome.finder_regions.is_empty() {
                let targeted = retry_regions_with_rqrr(gray_img, &outcome.finder_regions);
                merge_unique(&mut all_results, targeted);
            }
        }
    }

    if !all_results.is_empty() {
        return Ok(all_results);
    }

    // ================= 第三步：全局兜底（仅当全图连定位都没找到时触发） =================
    debug_log!("⚠️ 全局粗筛未找到任何定位区域，开始全局增强兜底...");

    // 策略 2: 对比度拉伸
    let mut enhanced_bytes = gray_img.clone().into_raw();
    let (min, max) = enhanced_bytes
        .iter()
        .fold((255u8, 0u8), |(mn, mx), &v| (mn.min(v), mx.max(v)));

    let enhanced_img = if max > min && (max - min) <= 200 {
        let factor = 255.0 / (max - min) as f32;
        for v in enhanced_bytes.iter_mut() {
            *v = ((((*v as f32) - (min as f32)) * factor).clamp(0.0, 255.0)) as u8;
        }
        GrayImage::from_raw(width, height, enhanced_bytes).unwrap()
    } else {
        gray_img.clone()
    };

    // [坑3] 解码结果与局部补刀结果合并，不再"解出一个就扔掉其余定位"
    if let Some(outcome) = try_scan(&enhanced_img, make_config(density_x, density_y)) {
        let mut merged = outcome.decoded;
        if !outcome.finder_regions.is_empty() {
            let targeted = retry_regions_with_rqrr(&enhanced_img, &outcome.finder_regions);
            merge_unique(&mut merged, targeted);
        }
        if !merged.is_empty() {
            return Ok(merged);
        }
    }

    // 策略 2.5: Otsu 二值化
    let thresh = otsu_threshold(&enhanced_img);
    let binarized_bytes: Vec<u8> = enhanced_img
        .clone()
        .into_raw()
        .iter()
        .map(|&v| if v < thresh { 0u8 } else { 255u8 })
        .collect();
    let binarized_img = GrayImage::from_raw(width, height, binarized_bytes).unwrap();

    if let Some(outcome) = try_scan(&binarized_img, make_config(density_x, density_y)) {
        let mut merged = outcome.decoded;
        if !outcome.finder_regions.is_empty() {
            let targeted = retry_regions_with_rqrr(&binarized_img, &outcome.finder_regions);
            merge_unique(&mut merged, targeted);
        }
        if !merged.is_empty() {
            return Ok(merged);
        }
    }

    // 策略 3: 终极兜底，增强图放大 2 倍，直接扔给 rqrr 扫全图
    if width < 2500 && height < 2500 {
        let scaled_img =
            imageops::resize(&enhanced_img, width * 2, height * 2, FilterType::Lanczos3);
        if let Some(mut res) = decode_with_rqrr(&scaled_img) {
            for item in &mut res {
                for p in &mut item.points {
                    p.x /= 2.0;
                    p.y /= 2.0;
                }
            }
            debug_log!("✅ 策略 [3-全局放大2倍] 由 rqrr 成功兜底");
            return Ok(res);
        }
    }

    Err("未识别到二维码".to_string())
}

// ================= 辅助：FinderRegion 包围盒 =================
type Rect = (u32, u32, u32, u32);

fn get_region_bounds(region: &FinderRegion) -> Rect {
    // zedbar 0.7.0 的 FinderRegion 直接暴露了 x/y/width/height 字段
    (region.x, region.y, region.width, region.height)
}

// ================= 局部靶向重试逻辑 =================
fn retry_regions_with_rqrr(original_img: &GrayImage, regions: &[FinderRegion]) -> Vec<ScanResult> {
    let mut results = Vec::new();
    let img_w = original_img.width();
    let img_h = original_img.height();

    // [坑2] 先过滤噪声 region，再按面积从大到小排序，最后截断到上限
    // 真实二维码的定位角不会小到 16px 以下，过滤很安全
    let mut candidates: Vec<&FinderRegion> = regions
        .iter()
        .filter(|r| r.width >= 16 && r.height >= 16)
        .collect();
    candidates.sort_by_key(|r| std::cmp::Reverse(r.width as u64 * r.height as u64));
    candidates.truncate(MAX_RETRY_REGIONS);

    if candidates.is_empty() {
        return results;
    }

    debug_log!(
        "🔍 局部重试：原始 region {} 个，过滤排序后保留 {} 个",
        regions.len(),
        candidates.len()
    );

    for region in candidates {
        let (rx, ry, rw, rh) = get_region_bounds(region);

        // 1. 外扩：补静区，防止切掉边缘码元，上下左右各扩 15%，最少 8px
        let padding = (rw.max(rh) as f32 * 0.15).max(8.0) as u32;
        let crop_x = rx.saturating_sub(padding);
        let crop_y = ry.saturating_sub(padding);
        let crop_w = (rw + padding * 2).min(img_w.saturating_sub(crop_x));
        let crop_h = (rh + padding * 2).min(img_h.saturating_sub(crop_y));

        if crop_w < 20 || crop_h < 20 {
            continue;
        }

        // 2. 裁剪
        let cropped = imageops::crop_imm(original_img, crop_x, crop_y, crop_w, crop_h).to_image();

        // 3. 放大：用 Lanczos3 锐利插值
        let scale = 3u32;
        let scaled = imageops::resize(
            &cropped,
            crop_w * scale,
            crop_h * scale,
            FilterType::Lanczos3,
        );

        // 4. 局部解码
        if let Some(mut local_results) = decode_with_rqrr(&scaled) {
            debug_log!(
                "✅ 局部重试成功 (rqrr)：区域 [{}, {}] 尺寸 {}x{}",
                crop_x,
                crop_y,
                crop_w,
                crop_h
            );

            // 5. 坐标平移：从局部图坐标还原到原图坐标
            for res in &mut local_results {
                for p in &mut res.points {
                    p.x = (p.x / scale as f32) + crop_x as f32;
                    p.y = (p.y / scale as f32) + crop_y as f32;
                }
            }
            results.extend(local_results);
        }
    }

    results
}

// ================= 调用 rqrr 0.11 解码 =================
fn decode_with_rqrr(gray_img: &GrayImage) -> Option<Vec<ScanResult>> {
    let mut prepared = rqrr::PreparedImage::prepare(gray_img.clone());
    let grids = prepared.detect_grids();
    let mut decoded = Vec::new();

    for grid in grids {
        if let Ok((_meta, content)) = grid.decode() {
            let bounds = grid.bounds;
            let points = bounds
                .iter()
                .map(|p| Point {
                    x: p.x as f32,
                    y: p.y as f32,
                })
                .collect();
            decoded.push(ScanResult {
                text: content,
                format: "QRCode(rqrr)".to_string(),
                points,
            });
        }
    }

    if decoded.is_empty() {
        None
    } else {
        Some(decoded)
    }
}

// ================= 改造后的 zedbar 扫图 =================
fn try_scan(gray_img: &GrayImage, config: DecoderConfig) -> Option<ScanOutcome> {
    let width = gray_img.width();
    let height = gray_img.height();

    // [坑1] 直接用图像缓冲的切片，省掉一次整图 memcpy
    let mut zimg = match Image::from_gray(gray_img.as_raw().as_slice(), width, height) {
        Ok(img) => img,
        Err(_) => return None,
    };

    let mut scanner = Scanner::with_config(config);
    let scan_result = scanner.scan(&mut zimg);

    let mut decoded = Vec::new();
    for sym in scan_result.symbols() {
        let Some(raw_bytes) = sym.raw_data() else {
            continue;
        };
        let points: Vec<Point> = sym
            .points()
            .iter()
            .map(|p| Point {
                x: p.x as f32,
                y: p.y as f32,
            })
            .collect();

        let text = match std::str::from_utf8(raw_bytes) {
            Ok(utf8_str) => utf8_str.to_string(),
            Err(_) => {
                let (decoded_text, _, _) = GBK.decode(raw_bytes);
                decoded_text.to_string()
            }
        };

        decoded.push(ScanResult {
            text,
            format: format!("{:?}", sym.symbol_type()),
            points,
        });
    }

    let finder_regions = scan_result.finder_regions().to_vec();

    // [坑5] 调试输出走门控宏，release 下整体消失
    debug_log!(
        "[try_scan] 图 {}x{} | 解码成功 {} | 定位到但未解码 {}",
        width,
        height,
        decoded.len(),
        finder_regions.len()
    );

    if decoded.is_empty() && finder_regions.is_empty() {
        None
    } else {
        Some(ScanOutcome {
            decoded,
            finder_regions,
        })
    }
}
