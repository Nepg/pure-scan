// src/qr.rs
use encoding_rs::GBK;
use image::{
    GrayImage, Luma, RgbaImage,
    imageops::{self, FilterType},
};
use zedbar::config::QrCode;
use zedbar::scanner::FinderRegion;
use zedbar::{DecoderConfig, Image, Scanner};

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

// ================= 色彩投影枚举与生成 =================
#[derive(Clone, Copy)]
enum ChannelMode {
    Max,
}

fn generate_projection(rgba: &RgbaImage, mode: ChannelMode) -> GrayImage {
    let (w, h) = (rgba.width(), rgba.height());
    let mut buf = Vec::with_capacity((w as usize) * (h as usize));
    for px in rgba.as_raw().chunks_exact(4) {
        let r = px[0];
        let g = px[1];
        let b = px[2];
        let v = match mode {
            ChannelMode::Max => r.max(g).max(b),
        };
        buf.push(v);
    }
    GrayImage::from_raw(w, h, buf).unwrap()
}

// ================= 两种 ZBar 配置 =================
fn make_fast_config() -> DecoderConfig {
    DecoderConfig::new()
        .enable(QrCode)
        .test_inverted(true)
        .retry_undecoded_regions(true)
}

// ================= 入口：改为闭包回调 =================
pub fn scan_rgba_image_stream<F>(rgba: &RgbaImage, mut on_result: F)
where
    F: FnMut(ScanResult),
{
    let mut emitted_results: Vec<ScanResult> = Vec::new();

    // 极速通道：标准灰度
    let luma = imageops::grayscale(rgba);
    scan_gray_with_config(&luma, &mut emitted_results, &mut on_result);

    // 极速通道：Max 投影（如果前面什么都没扫到）
    if emitted_results.is_empty() {
        let max_img = generate_projection(rgba, ChannelMode::Max);
        scan_gray_with_config(&max_img, &mut emitted_results, &mut on_result);
    }
}

fn scan_gray_with_config<F>(
    gray_img: &GrayImage,
    emitted_results: &mut Vec<ScanResult>,
    on_result: &mut F,
) where
    F: FnMut(ScanResult),
{
    let width = gray_img.width();
    let height = gray_img.height();
    let min_dim = width.min(height);

    let mut pending_regions = Vec::new();
    let mut scale_factor = 1.0;

    // 1. 小图强制放大 3 倍
    let mut working_img = gray_img.clone();
    if min_dim <= 300 {
        working_img = imageops::resize(&working_img, width * 3, height * 3, FilterType::Lanczos3);
        scale_factor = 3.0;
    }
    let working_w = working_img.width();
    let working_h = working_img.height();
    let base_pad = (min_dim as f32 * 0.1).max(24.0) as u32;
    let pad_size = (base_pad as f32 * scale_factor) as u32;

    // ================= 第一轮：全局粗筛 =================
    let (padded_img, pad_offset) = add_padding(&working_img, pad_size);

    if let Some(outcome) = try_scan(&padded_img, make_fast_config()) {
        let mut decoded = outcome.decoded;
        for res in &mut decoded {
            for p in &mut res.points {
                p.x = (p.x - pad_offset as f32) / scale_factor;
                p.y = (p.y - pad_offset as f32) / scale_factor;
            }
        }

        // 第一轮只要扫出来了，立刻回调！
        emit_unique_results(emitted_results, decoded, on_result);

        if scale_factor == 1.0 {
            pending_regions = outcome.finder_regions;
        }
    }

    // ================= 第二轮：局部靶向重试 =================
    if !pending_regions.is_empty() {
        retry_regions_with_zedbar(
            emitted_results,
            on_result,
            gray_img,
            &pending_regions,
            pad_offset,
        );
    }

    // 如果已经有结果了，直接结束
    if !emitted_results.is_empty() {
        return;
    }

    // ================= 第三轮：全图增强兜底 =================
    let mut enhanced_bytes = working_img.clone().into_raw();
    let (min_val, max_val) = enhanced_bytes
        .iter()
        .fold((255u8, 0u8), |(mn, mx), &v| (mn.min(v), mx.max(v)));
    let enhanced_img = if max_val > min_val && (max_val - min_val) <= 200 {
        let factor = 255.0 / (max_val - min_val) as f32;
        for v in enhanced_bytes.iter_mut() {
            *v = ((((*v as f32) - (min_val as f32)) * factor).clamp(0.0, 255.0)) as u8;
        }
        GrayImage::from_raw(working_w, working_h, enhanced_bytes).unwrap()
    } else {
        working_img.clone()
    };

    let (padded_enh, pad_off_enh) = add_padding(&enhanced_img, pad_size);
    if let Some(mut outcome) = try_scan(&padded_enh, make_fast_config()) {
        for item in &mut outcome.decoded {
            for p in &mut item.points {
                p.x = (p.x - pad_off_enh as f32) / scale_factor;
                p.y = (p.y - pad_off_enh as f32) / scale_factor;
            }
        }
        emit_unique_results(emitted_results, outcome.decoded, on_result);
    }
}

// ================= 辅助函数 =================
fn emit_unique_results<F>(emitted: &mut Vec<ScanResult>, res: Vec<ScanResult>, on_result: &mut F)
where
    F: FnMut(ScanResult),
{
    for item in res {
        let is_dup = emitted
            .iter()
            .any(|r| r.text == item.text && points_close(&r.points, &item.points, 30.0));
        if !is_dup {
            emitted.push(item.clone());
            on_result(item); // 🌟 触发闭包回调
        }
    }
}

fn retry_regions_with_zedbar<F>(
    emitted_results: &mut Vec<ScanResult>,
    on_result: &mut F,
    original_img: &GrayImage,
    regions: &[FinderRegion],
    pad_offset: u32,
) where
    F: FnMut(ScanResult),
{
    let img_w = original_img.width();
    let img_h = original_img.height();
    let mut candidates: Vec<&FinderRegion> = regions
        .iter()
        .filter(|r| r.width >= 16 && r.height >= 16)
        .collect();

    candidates.sort_by_key(|r| std::cmp::Reverse(r.width as u64 * r.height as u64));
    candidates.truncate(4);

    for region in candidates {
        let (rx, ry, rw, rh) = get_region_bounds(region);
        let real_rx = rx.saturating_sub(pad_offset);
        let real_ry = ry.saturating_sub(pad_offset);
        let padding = (rw.max(rh) as f32 * 0.5).max(32.0) as u32;
        let crop_x = real_rx.saturating_sub(padding);
        let crop_y = real_ry.saturating_sub(padding);
        let crop_w = (rw + padding * 2).min(img_w.saturating_sub(crop_x));
        let crop_h = (rh + padding * 2).min(img_h.saturating_sub(crop_y));

        if crop_w < 20 || crop_h < 20 {
            continue;
        }

        let cropped = imageops::crop_imm(original_img, crop_x, crop_y, crop_w, crop_h).to_image();
        let scale = 3;
        let scaled = imageops::resize(
            &cropped,
            crop_w * scale,
            crop_h * scale,
            FilterType::Lanczos3,
        );
        let (padded_scaled, pad_off) = add_padding(&scaled, 24);

        if let Some(outcome) = try_scan(&padded_scaled, make_fast_config()) {
            let mut local_results = outcome.decoded;
            for res in &mut local_results {
                for p in &mut res.points {
                    p.x = (p.x - pad_off as f32) / scale as f32 + crop_x as f32;
                    p.y = (p.y - pad_off as f32) / scale as f32 + crop_y as f32;
                }
            }
            emit_unique_results(emitted_results, local_results, on_result);
        }
    }
}

fn add_padding(img: &GrayImage, padding: u32) -> (GrayImage, u32) {
    let new_w = img.width() + padding * 2;
    let new_h = img.height() + padding * 2;
    let mut padded = GrayImage::from_pixel(new_w, new_h, Luma([255u8]));
    imageops::overlay(&mut padded, img, padding as i64, padding as i64);
    (padded, padding)
}

fn center_of(pts: &[Point]) -> Option<(f32, f32)> {
    if pts.is_empty() {
        return None;
    }
    let n = pts.len() as f32;
    let sx: f32 = pts.iter().map(|p| p.x).sum();
    let sy: f32 = pts.iter().map(|p| p.y).sum();
    Some((sx / n, sy / n))
}

fn points_close(a: &[Point], b: &[Point], threshold: f32) -> bool {
    match (center_of(a), center_of(b)) {
        (Some((ax, ay)), Some((bx, by))) => {
            let dx = ax - bx;
            let dy = ay - by;
            (dx * dx + dy * dy).sqrt() <= threshold
        }
        _ => true,
    }
}

fn get_region_bounds(region: &FinderRegion) -> (u32, u32, u32, u32) {
    (region.x, region.y, region.width, region.height)
}

fn try_scan(gray_img: &GrayImage, config: DecoderConfig) -> Option<ScanOutcome> {
    let width = gray_img.width();
    let height = gray_img.height();
    let raw_bytes = gray_img.as_raw();
    let mut zimg = match Image::from_gray(raw_bytes.as_slice(), width, height) {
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
    if decoded.is_empty() && finder_regions.is_empty() {
        None
    } else {
        Some(ScanOutcome {
            decoded,
            finder_regions,
        })
    }
}
