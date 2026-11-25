// src/utils/qrScanner.js
import jsQR from "jsqr";

/**
 * 从 Canvas 中识别二维码内容
 * @param {HTMLCanvasElement} canvas
 * @returns {{ success: boolean; dataList: string[]; message?: string }}
 */
export function scanImageFromCanvas(canvas) {
  const ctx = canvas.getContext("2d");
  const imageData = ctx.getImageData(0, 0, canvas.width, canvas.height);
  const code = jsQR(imageData.data, imageData.width, imageData.height);

  if (code?.data) {
    return {
      success: true,
      dataList: [code.data],
    };
  } else {
    return {
      success: false,
      dataList: [],
      message: "未识别到二维码",
    };
  }
}
