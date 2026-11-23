#!/usr/bin/env python3
"""
修复文件中混入的U+2011非标准全角短横杠，替换为标准ASCII减号 `-`
会自动生成 .bak 备份文件，防止误改
"""
import os

BAD_DASH = "\u2011"  # 问题字符：? （非断连字符，复制聊天内容经常带进来）
GOOD_DASH = "-"      # 标准键盘半角减号


def fix_file(filepath: str):
    if not os.path.exists(filepath):
        print(f"[错误] 文件不存在: {filepath}")
        return

    # 读取原始文件
    with open(filepath, "r", encoding="utf-8") as f:
        content = f.read()

    if BAD_DASH not in content:
        print(f"[跳过] 未检测到异常横杠：{filepath}")
        return

    bak_path = filepath + ".bak"
    # 备份原文件
    with open(bak_path, "w", encoding="utf-8") as f:
        f.write(content)
    print(f"[备份] 原始文件已保存至 {bak_path}")

    # 执行替换
    new_content = content.replace(BAD_DASH, GOOD_DASH)
    with open(filepath, "w", encoding="utf-8") as f:
        f.write(new_content)

    print(f"[完成] 已修复：{filepath}")


def main():
    print("===== 异常横杠修复工具 =====")
    print("将聊天复制带来的 U+2011(?) 替换为标准 '-'")
    filename = input("请输入待修复文件名(例如 ResultPanel.vue): ").strip()
    fix_file(filename)


if __name__ == "__main__":
    main()
