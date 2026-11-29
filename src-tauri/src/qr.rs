use image::{
    DynamicImage, GrayImage, RgbaImage,
    imageops::{self, FilterType},
};
use rxing::{
    BarcodeFormat, BinaryBitmap, DecodeHintType, DecodeHintValue, DecodingHintDictionary,
    Luma8LuminanceSource, Reader, common::HybridBinarizer,
};
use std::collections::HashSet;

#[derive(serde::Serialize)]
pub struct ScanResult {
    pub text: String,
    pub format: String,
}

#[tauri::command]
pub fn scan_qr_from_image_data(
    image_data: Vec<u8>,
    width: u32,
    height: u32,
) -> Result<ScanResult, String> {
    println!("scan input size: w={}, h={}", width, height);

    let img = RgbaImage::from_raw(width, height, image_data)
        .ok_or_else(|| "图像数据格式不匹配".to_string())?;
    let gray_img = DynamicImage::ImageRgba8(img).to_luma8();

    // 策略1：原图直接扫
    if let Some(content) = try_scan_with_rxing(&gray_img) {
        println!("已原图直接扫");
        return Ok(content);
    }

    // 策略2：两级放大，放大后最大边长不超过1200
    const MAX_SCALED_SIZE: u32 = 1200;

    // 先尝试 ×2
    if width * 2 <= MAX_SCALED_SIZE && height * 2 <= MAX_SCALED_SIZE {
        println!("进入乘以2");
        let scaled2 = imageops::resize(&gray_img, width * 2, height * 2, FilterType::Nearest);
        if let Some(content) = try_scan_with_rxing(&scaled2) {
            println!("已乘以2");
            return Ok(content);
        }
    }
    // ×2失败，条件允许才尝试 ×3
    if width * 3 <= MAX_SCALED_SIZE && height * 3 <= MAX_SCALED_SIZE {
        println!("进入乘以3");
        let scaled3 = imageops::resize(&gray_img, width * 3, height * 3, FilterType::Nearest);
        if let Some(content) = try_scan_with_rxing(&scaled3) {
            println!("已乘以3");
            return Ok(content);
        }
    }

    // 策略3：对比度拉伸修复
    let mut enhanced_bytes = gray_img.clone().into_raw();
    let (min, max) = enhanced_bytes
        .iter()
        .fold((255u8, 0u8), |(min, max), &v| (min.min(v), max.max(v)));

    if max > min && (max - min) < 150 {
        let factor = 255.0 / (max - min) as f32;
        for v in enhanced_bytes.iter_mut() {
            *v = (((*v as f32) - (min as f32)) * factor).clamp(0.0, 255.0) as u8;
        }
        let enhanced_img = GrayImage::from_raw(width, height, enhanced_bytes).unwrap();
        if let Some(content) = try_scan_with_rxing(&enhanced_img) {
            println!("对比度增强原图识别成功");
            return Ok(content);
        }

        // ==========新增：对比度增强之后，再两级放大重试==========
        const MAX_SCALED_SIZE: u32 = 1200;
        // ×2
        if width * 2 <= MAX_SCALED_SIZE && height * 2 <= MAX_SCALED_SIZE {
            let enh_scaled2 =
                imageops::resize(&enhanced_img, width * 2, height * 2, FilterType::Nearest);
            println!("对比度增强后执行 ×2");
            if let Some(content) = try_scan_with_rxing(&enh_scaled2) {
                println!("对比度增强 ×2 识别成功");
                return Ok(content);
            }
        }
        // ×3
        if width * 3 <= MAX_SCALED_SIZE && height * 3 <= MAX_SCALED_SIZE {
            let enh_scaled3 =
                imageops::resize(&enhanced_img, width * 3, height * 3, FilterType::Nearest);
            println!("对比度增强后执行 ×3");
            if let Some(content) = try_scan_with_rxing(&enh_scaled3) {
                println!("对比度增强 ×3 识别成功");
                return Ok(content);
            }
        }
    }

    // 策略4：反色重试，处理深色背景白色二维码（PPT/深色网页高频场景）
    let mut inverted_img = gray_img.clone();
    for px in inverted_img.iter_mut() {
        *px = 255 - *px;
    }
    if let Some(content) = try_scan_with_rxing(&inverted_img) {
        println!("已反色重试");
        return Ok(content);
    }

    // 反色 ×2
    if width * 2 <= MAX_SCALED_SIZE && height * 2 <= MAX_SCALED_SIZE {
        let inv_scaled2 =
            imageops::resize(&inverted_img, width * 2, height * 2, FilterType::Nearest);
        println!("反色后执行 ×2");
        if let Some(content) = try_scan_with_rxing(&inv_scaled2) {
            println!("反色 ×2 识别成功");
            return Ok(content);
        }
    }

    // 反色 ×3
    if width * 3 <= MAX_SCALED_SIZE && height * 3 <= MAX_SCALED_SIZE {
        let inv_scaled3 =
            imageops::resize(&inverted_img, width * 3, height * 3, FilterType::Nearest);
        println!("反色后执行 ×3");
        if let Some(content) = try_scan_with_rxing(&inv_scaled3) {
            println!("反色 ×3 识别成功");
            return Ok(content);
        }
    }

    Err("未识别到二维码/条形码".to_string())
}

fn try_scan_with_rxing(gray_img: &GrayImage) -> Option<ScanResult> {
    let width = gray_img.width();
    let height = gray_img.height();
    let raw_bytes = gray_img.clone().into_raw();

    let source = Luma8LuminanceSource::new(raw_bytes, width, height);
    let mut bitmap = BinaryBitmap::new(HybridBinarizer::new(source));

    let mut reader = rxing::MultiFormatReader::default();
    let mut hints = DecodingHintDictionary::default();

    //  1：开启 TRY_HARDER
    hints.insert(DecodeHintType::TRY_HARDER, DecodeHintValue::TryHarder(true));

    //  2：精准指定格式，防止在杂乱的背景中被冷门格式误导
    hints.insert(
        DecodeHintType::POSSIBLE_FORMATS,
        DecodeHintValue::PossibleFormats(HashSet::from([
            BarcodeFormat::QR_CODE,
            BarcodeFormat::CODE_128,
            BarcodeFormat::EAN_13,
            BarcodeFormat::EAN_8,
            BarcodeFormat::CODE_39,
            BarcodeFormat::UPC_A,
            BarcodeFormat::UPC_E,
            BarcodeFormat::ITF,
            BarcodeFormat::CODABAR,
        ])),
    );

    reader.set_hints(&hints);

    if let Ok(result) = reader.decode(&mut bitmap) {
        Some(ScanResult {
            text: result.getText().to_string(),
            format: format!("{:?}", result.getBarcodeFormat()),
        })
    } else {
        None
    }
}
