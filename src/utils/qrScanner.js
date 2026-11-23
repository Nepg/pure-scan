import jsQR from "jsqr";

/**
 * 从 Canvas 中识别二维码内容
 * @param {HTMLCanvasElement} canvas
 * @returns {string[]} 识别结果数组
 */
export function scanImageFromCanvas(canvas) {
  const ctx = canvas.getContext("2d");
  const imageData = ctx.getImageData(0, 0, canvas.width, canvas.height);
  const code = jsQR(imageData.data, imageData.width, imageData.height);
  return code?.data ? [code.data] : [];
}
