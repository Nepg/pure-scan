use image::{
    DynamicImage, GrayImage, RgbaImage,
    imageops::{self, FilterType},
};
use rxing::BinaryBitmap;
use rxing::Luma8LuminanceSource;
use rxing::Reader;
use rxing::common::HybridBinarizer;

#[tauri::command]
pub fn scan_qr_from_image_data(
    image_data: Vec<u8>,
    width: u32,
    height: u32,
) -> Result<String, String> {
    // 1. 将前端的 RGBA 像素数组转成图像
    let img = RgbaImage::from_raw(width, height, image_data)
        .ok_or_else(|| "图像数据格式不匹配".to_string())?;

    // 2. 转成灰度图
    let gray_img = DynamicImage::ImageRgba8(img).to_luma8();

    // 【策略 1】: 直接识别原图（应对绝大多数清晰场景，速度极快）
    if let Some(content) = try_scan_with_rxing(&gray_img) {
        return Ok(content);
    }

    // 【策略 2】: 如果失败，放大 3 倍后再识别（专治分辨率太低、小尺寸二维码）
    // 注意：如果图片本身已经很大（比如超过 2000px），就不放大了，避免无谓的内存消耗
    if width < 2000 && height < 2000 {
        // 使用 FilterType::Nearest (最近邻插值)，它可以完美保留黑白像素块，不会产生模糊
        let scaled_img = imageops::resize(&gray_img, width * 3, height * 3, FilterType::Nearest);

        if let Some(content) = try_scan_with_rxing(&scaled_img) {
            return Ok(content);
        }
    }

    Err("未识别到二维码".to_string())
}

/// 封装单次使用 rxing 识别的逻辑
fn try_scan_with_rxing(gray_img: &GrayImage) -> Option<String> {
    let width = gray_img.width();
    let height = gray_img.height();
    let raw_bytes = gray_img.clone().into_raw();

    // 构造 Luma8LuminanceSource
    let source = Luma8LuminanceSource::new(raw_bytes, width, height);
    let mut bitmap = BinaryBitmap::new(HybridBinarizer::new(source));

    // 使用 QRCodeReader 解码
    let mut reader = rxing::qrcode::QRCodeReader::new();

    if let Ok(result) = reader.decode(&mut bitmap) {
        Some(result.getText().to_string())
    } else {
        None
    }
}
