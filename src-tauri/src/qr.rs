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
    let img = RgbaImage::from_raw(width, height, image_data)
        .ok_or_else(|| "图像数据格式不匹配".to_string())?;

    let gray_img = DynamicImage::ImageRgba8(img).to_luma8();

    // 策略 1：原图直接扫
    if let Some(content) = try_scan_with_rxing(&gray_img) {
        return Ok(content);
    }

    // 策略 2：放大 3 倍再扫（针对小条码）
    if width < 2000 && height < 2000 {
        let scaled_img = imageops::resize(&gray_img, width * 3, height * 3, FilterType::Nearest);
        if let Some(content) = try_scan_with_rxing(&scaled_img) {
            return Ok(content);
        }
    }

    // 策略 3：对比度增强后再扫（针对背景杂乱）
    let mut enhanced_bytes = gray_img.into_raw();
    let (min, max) = enhanced_bytes
        .iter()
        .fold((255u8, 0u8), |(min, max), &v| (min.min(v), max.max(v)));

    // 如果对比度太低（比如屏幕有点灰，或条形码颜色很浅），强行拉伸
    if max > min && (max - min) < 150 {
        let factor = 255.0 / (max - min) as f32;
        for v in enhanced_bytes.iter_mut() {
            *v = (((*v as f32) - (min as f32)) * factor).clamp(0.0, 255.0) as u8;
        }
        let enhanced_img = GrayImage::from_raw(width, height, enhanced_bytes).unwrap();
        if let Some(content) = try_scan_with_rxing(&enhanced_img) {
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

    // 🔥 核心配置 1：开启 TRY_HARDER
    hints.insert(DecodeHintType::TRY_HARDER, DecodeHintValue::TryHarder(true));

    // 🔥 核心配置 2：精准指定格式，防止在杂乱的背景中被冷门格式误导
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
