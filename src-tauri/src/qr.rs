use image::{
    DynamicImage, GrayImage, RgbaImage,
    imageops::{self, FilterType},
};
use rxing::BinaryBitmap;
use rxing::Luma8LuminanceSource;
use rxing::Reader;
use rxing::common::HybridBinarizer;

// 1. 定义返回结构体
#[derive(serde::Serialize)]
pub struct ScanResult {
    pub text: String,
    pub format: String,
}

#[tauri::command]
// 返回类型必须是 Result<ScanResult, String>
pub fn scan_qr_from_image_data(
    image_data: Vec<u8>,
    width: u32,
    height: u32,
) -> Result<ScanResult, String> {
    let img = RgbaImage::from_raw(width, height, image_data)
        .ok_or_else(|| "图像数据格式不匹配".to_string())?;

    let gray_img = DynamicImage::ImageRgba8(img).to_luma8();

    // 策略 1
    if let Some(content) = try_scan_with_rxing(&gray_img) {
        return Ok(content);
    }

    // 策略 2
    if width < 2000 && height < 2000 {
        let scaled_img = imageops::resize(&gray_img, width * 3, height * 3, FilterType::Nearest);
        if let Some(content) = try_scan_with_rxing(&scaled_img) {
            return Ok(content);
        }
    }

    Err("未识别到二维码".to_string())
}

/// 封装单次识别
// 返回类型必须是 Option<ScanResult>
fn try_scan_with_rxing(gray_img: &GrayImage) -> Option<ScanResult> {
    let width = gray_img.width();
    let height = gray_img.height();
    let raw_bytes = gray_img.clone().into_raw();

    let source = Luma8LuminanceSource::new(raw_bytes, width, height);
    let mut bitmap = BinaryBitmap::new(HybridBinarizer::new(source));

    let mut reader = rxing::MultiFormatReader::default();

    if let Ok(result) = reader.decode(&mut bitmap) {
        let text = result.getText().to_string();
        let format = format!("{:?}", result.getBarcodeFormat());

        Some(ScanResult { text, format })
    } else {
        None
    }
}
