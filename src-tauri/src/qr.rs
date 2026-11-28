use image::{DynamicImage, RgbaImage};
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
    let raw_bytes = gray_img.into_raw();

    // 3. 直接使用 u32 类型的 width/height 构造 Luma8LuminanceSource
    let source = Luma8LuminanceSource::new(raw_bytes, width, height);

    // 4. HybridBinarizer 直接接收 source，不需要 Box
    let mut bitmap = BinaryBitmap::new(HybridBinarizer::new(source));

    // 5. 调用 QRCodeReader 解码
    let mut reader = rxing::qrcode::QRCodeReader::new();
    match reader.decode(&mut bitmap) {
        Ok(result) => Ok(result.getText().to_string()),
        Err(_) => Err("未识别到二维码".to_string()),
    }
}
