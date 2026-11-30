use encoding_rs::GBK;
use image::{
    DynamicImage, GrayImage, RgbaImage,
    imageops::{self, FilterType},
};
use zedbar::config::QrCode;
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

#[tauri::command]
pub fn scan_qr_from_image_data(
    image_data: Vec<u8>,
    width: u32,
    height: u32,
) -> Result<Vec<ScanResult>, String> {
    let img = RgbaImage::from_raw(width, height, image_data)
        .ok_or_else(|| "图像数据格式不匹配".to_string())?;
    let gray_img = DynamicImage::ImageRgba8(img).to_luma8();
    scan_gray_image(&gray_img)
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

/// Otsu自动二值阈值，无外部依赖，专门对付Phone‑call这类灰度漂移/点状二维码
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
        // ==========修复：hist[t] u32 → u64 ==========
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
        // .enable(Code128)
        // .enable(Ean13)
        // .enable(Ean8)
        // .enable(Code39)
        // .enable(Upca)
        // .enable(Upce)
        // .enable(I25)
        // .enable(Codabar)
        .test_inverted(true)
        .retry_undecoded_regions(true)
        .scan_density(dx, dy)
}

/// 识别核心：入参已经是灰度图，多策略预处理，适配小裁剪选区 & Phone‑call点状QR
pub fn scan_gray_image(gray_img: &GrayImage) -> Result<Vec<ScanResult>, String> {
    let width = gray_img.width();
    let height = gray_img.height();

    // 根据短边动态切换扫描密度：小选区<400使用(1,1)逐行采样；大图(2,2)保速度
    let min_dim = width.min(height);
    let (density_x, density_y) = if min_dim < 400 { (1, 1) } else { (2, 2) };

    // 【策略 1】直接扫原灰度
    let config1 = make_config(density_x, density_y);
    if let Some(res) = try_scan(gray_img, config1) {
        return Ok(res);
    }

    // 【策略 2】对比度拉伸
    let mut enhanced_bytes = gray_img.clone().into_raw();
    let (min, max) = enhanced_bytes
        .iter()
        .fold((255u8, 0u8), |(mn, mx), &v| (mn.min(v), mx.max(v)));
    let enhanced_img = if max > min && (max - min) <= 200 {
        let factor = 255.0 / (max - min) as f32;
        for v in enhanced_bytes.iter_mut() {
            *v = (((*v as f32) - (min as f32)) * factor).clamp(0.0, 255.0) as u8;
        }
        GrayImage::from_raw(width, height, enhanced_bytes).unwrap()
    } else {
        gray_img.clone()
    };

    let config2 = make_config(density_x, density_y);
    if let Some(res) = try_scan(&enhanced_img, config2) {
        return Ok(res);
    }

    // 【策略 2.5】Otsu自动阈值二值化兜底（替换旧硬编码128）
    let thresh = otsu_threshold(&enhanced_img);
    let binarized_bytes: Vec<u8> = enhanced_img
        .clone()
        .into_raw()
        .iter()
        .map(|&v| if v < thresh { 0u8 } else { 255u8 })
        .collect();
    let binarized_img = GrayImage::from_raw(width, height, binarized_bytes).unwrap();

    let config25 = make_config(density_x, density_y);
    if let Some(res) = try_scan(&binarized_img, config25) {
        return Ok(res);
    }

    // 【策略 2.6】反转二值图，专门兜底：圆点亮度高于背景的Phone‑call截图
    let inv_bytes: Vec<u8> = binarized_img.as_raw().iter().map(|&v| 255u8 - v).collect();
    let inv_img = GrayImage::from_raw(width, height, inv_bytes).unwrap();
    let config_inv = make_config(density_x, density_y);
    if let Some(res) = try_scan(&inv_img, config_inv) {
        return Ok(res);
    }

    // 【策略 3】放大2倍扫描；点状QR改用Gaussian插值，替代Nearest避免碎锯齿
    if width < 2500 && height < 2500 {
        let scaled_img =
            imageops::resize(&enhanced_img, width * 2, height * 2, FilterType::Gaussian);

        // 放大后重新计算density
        let scaled_min_dim = scaled_img.width().min(scaled_img.height());
        let (sdx, sdy) = if scaled_min_dim < 400 { (1, 1) } else { (2, 2) };
        let config3 = make_config(sdx, sdy);

        if let Some(mut res) = try_scan(&scaled_img, config3) {
            for item in &mut res {
                for p in &mut item.points {
                    p.x /= 2.0;
                    p.y /= 2.0;
                }
            }
            return Ok(res);
        }
    }

    Err("未识别到二维码".to_string())
}

fn try_scan(gray_img: &GrayImage, config: DecoderConfig) -> Option<Vec<ScanResult>> {
    let width = gray_img.width();
    let height = gray_img.height();
    let raw_bytes = gray_img.clone().into_raw();
    let mut zimg = match Image::from_gray(&raw_bytes[..], width, height) {
        Ok(img) => img,
        Err(_) => return None,
    };
    let mut scanner = Scanner::with_config(config);
    let symbols = scanner.scan(&mut zimg);
    let mut out = Vec::new();
    for sym in symbols {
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
                let (decoded, _, _) = GBK.decode(raw_bytes);
                decoded.to_string()
            }
        };
        out.push(ScanResult {
            text,
            format: format!("{:?}", sym.symbol_type()),
            points,
        });
    }
    if out.is_empty() { None } else { Some(out) }
}
