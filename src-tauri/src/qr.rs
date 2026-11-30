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

/// 识别核心：入参已经是灰度图，三种策略原样保留
pub fn scan_gray_image(gray_img: &GrayImage) -> Result<Vec<ScanResult>, String> {
    let width = gray_img.width();
    let height = gray_img.height();

    // 【策略 1】直接扫原灰度
    let config = DecoderConfig::new()
        .enable(QrCode)
        .test_inverted(true)
        .scan_density(2, 2);
    if let Some(res) = try_scan(gray_img, config.clone()) {
        return Ok(res);
    }

    // 【策略 2】对比度拉伸（专治红码/彩码） -> 放宽触发条件
    let mut enhanced_bytes = gray_img.clone().into_raw();
    let (min, max) = enhanced_bytes
        .iter()
        .fold((255u8, 0u8), |(min, max), &v| (min.min(v), max.max(v)));

    // 修改点：阈值从 180 放宽到 200，确保浅红码能被拉伸
    let enhanced_img = if max > min && (max - min) <= 200 {
        let factor = 255.0 / (max - min) as f32;
        for v in enhanced_bytes.iter_mut() {
            *v = (((*v as f32) - (min as f32)) * factor).clamp(0.0, 255.0) as u8;
        }
        GrayImage::from_raw(width, height, enhanced_bytes).unwrap()
    } else {
        gray_img.clone()
    };

    if let Some(res) = try_scan(&enhanced_img, config.clone()) {
        return Ok(res);
    }

    // 【策略 2.5】新增：二值化兜底（针对极差极小、拉伸也救不回来的极浅红码）
    // 使用简单固定阈值(如128)强制黑白化，并开启反色测试
    let binarized_bytes: Vec<u8> = enhanced_img
        .clone()
        .into_raw()
        .iter()
        .map(|&v| if v < 128 { 0u8 } else { 255u8 })
        .collect();
    let binarized_img = GrayImage::from_raw(width, height, binarized_bytes).unwrap();
    if let Some(res) = try_scan(&binarized_img, config.clone()) {
        return Ok(res);
    }

    // 【策略 3】放大 2 倍扫（针对小尺寸）
    if width < 2500 && height < 2500 {
        let scaled_img =
            imageops::resize(&enhanced_img, width * 2, height * 2, FilterType::Nearest);
        let config_scale = DecoderConfig::new()
            .enable(QrCode)
            .test_inverted(true)
            .scan_density(1, 1);
        if let Some(mut res) = try_scan(&scaled_img, config_scale) {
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
