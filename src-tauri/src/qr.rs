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

    // 【策略 1】直接扫（2,2密度），移除了 retry_undecoded_regions，防止框变巨大
    let config = DecoderConfig::new()
        .enable(QrCode)
        .test_inverted(true)
        .scan_density(2, 2);

    if let Some(res) = try_scan(&gray_img, config.clone()) {
        return Ok(res);
    }

    // 【策略 2】对比度拉伸（专治红码、彩码，让它们变成深黑纯白）
    let mut enhanced_bytes = gray_img.clone().into_raw();
    let (min, max) = enhanced_bytes
        .iter()
        .fold((255u8, 0u8), |(min, max), &v| (min.min(v), max.max(v)));
    let enhanced_img = if max > min && (max - min) < 180 {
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

    // 【策略 3】放大 2 倍扫（专治全屏扫时的小尺寸红码）
    if width < 2500 && height < 2500 {
        let scaled_img =
            imageops::resize(&enhanced_img, width * 2, height * 2, FilterType::Nearest);
        let config_scale = DecoderConfig::new()
            .enable(QrCode)
            .test_inverted(true)
            .scan_density(1, 1);

        if let Some(mut res) = try_scan(&scaled_img, config_scale) {
            // 图放大了2倍，返回的坐标必须除以2还原回去，不然框会漂移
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
