import zhCN from "./zh-CN.json";
import en from "./en.json";

// 映射：VITE_LANG环境变量值 映射到json导入对象
const messages = {
  zh: zhCN,
  en: en,
};

// ✅构建时Vite静态替换 import.meta.env，打包后是硬编码字符串，运行时不能改
const BUILD_LANG = import.meta.env.VITE_LANG || "en";

export function t(key) {
  return messages[BUILD_LANG]?.[key] ?? messages.en[key];
}
