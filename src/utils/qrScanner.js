// src/utils/qrScanner.js
import { invoke } from "@tauri-apps/api/core";

/**
 * 从 Canvas 中识别二维码内容 (调用 Rust 后端处理)
 * @param {HTMLCanvasElement} canvas
 * @returns {Promise<{ success: boolean; dataList: string[]; message?: string }>}
 */
export async function scanImageFromCanvas(canvas) {
  const ctx = canvas.getContext("2d");
  // 获取截取区域的像素数据 (RGBA)
  const imageData = ctx.getImageData(0, 0, canvas.width, canvas.height);

  try {
    // 调用你在 lib.rs 中注册的 Rust 命令
    // 注意：为了 Tauri 序列化稳定，把 Uint8ClampedArray 转成普通 Array
    const dataArray = Array.from(imageData.data);

    // 改名成 result，因为现在拿到的不是文本了，是对象
    const result = await invoke("scan_qr_from_image_data", {
      imageData: dataArray,
      width: canvas.width,
      height: canvas.height,
    });

    return {
      success: true,
      // 提取 result.text 存入数组
      dataList: [result],
    };
  } catch (err) {
    // Rust 端抛出错误（比如 "未识别到二维码" 或 "解码失败"）
    return {
      success: false,
      dataList: [],
      message: typeof err === "string" ? err : "未识别到二维码",
    };
  }
}
