use encoding_rs::GBK;
use image::{DynamicImage, RgbaImage};
use zedbar::config::*;
use zedbar::{DecoderConfig, Image, Scanner};

#[derive(serde::Serialize, Debug, Clone)]
pub struct ScanResult {
    pub text: String,
    pub format: String,
}

#[tauri::command]
pub fn scan_qr_from_image_data(
    image_data: Vec<u8>,
    width: u32,
    height: u32,
) -> Result<Vec<ScanResult>, String> {
    let img = RgbaImage::from_raw(width, height, image_data)
        .ok_or_else(|| "图像数据格式不匹配".to_string())?;
    let dyn_img = DynamicImage::ImageRgba8(img);

    let gray_img = dyn_img.to_luma8();
    let gray_bytes: Vec<u8> = gray_img.into_raw();

    // 注意参数顺序：data在前，width,height在后
    let mut zimg = Image::from_gray(&gray_bytes[..], width, height)
        .map_err(|_err| "构建zedbar灰度图像失败".to_string())?;

    let config = DecoderConfig::new()
        .enable(QrCode)
        .enable(Code128)
        .enable(Ean13)
        .enable(Ean8)
        .enable(Code39)
        .enable(Upca)
        .enable(Upce)
        .enable(I25)
        .enable(Codabar)
        .test_inverted(true)
        .retry_undecoded_regions(true)
        .scan_density(2, 2);

    let mut scanner = Scanner::with_config(config);
    let symbols = scanner.scan(&mut zimg);

    let mut out = Vec::new();
    for sym in symbols {
        // raw_data() 返回 Option<&[u8]>，先解包
        let Some(raw_bytes) = sym.raw_data() else {
            continue;
        };

        let text = match std::str::from_utf8(raw_bytes) {
            Ok(utf8_str) => utf8_str.to_string(),
            Err(_) => {
                // UTF‑8解析失败，尝试GBK解码
                let (decoded, _, _) = GBK.decode(raw_bytes);
                decoded.to_string()
            }
        };

        out.push(ScanResult {
            text,
            format: format!("{:?}", sym.symbol_type()),
        });
    }

    if out.is_empty() {
        return Err("未识别到条码".to_string());
    }
    Ok(out)
}
