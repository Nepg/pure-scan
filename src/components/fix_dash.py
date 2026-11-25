#!/usr/bin/env python3
"""
修复文件中混入的U+2011非标准全角短横杠，替换为标准ASCII减号 `-`
 1 -> 修复指定的单个文件
 2 -> 修复本脚本同目录下的其他全部文件（自动跳过 .bak 与脚本自身）
会自动生成 .bak 备份文件，防止误改
"""
import os

BAD_DASH = "\u2011"   # 问题字符：? （非断连字符，复制聊天内容经常带进来）
GOOD_DASH = "-"       # 标准键盘半角减号


def fix_file(filepath: str) -> str:
    """返回 'fixed' / 'clean' / 'skip' / 'error'"""
    if not os.path.isfile(filepath):
        print(f"[错误] 文件不存在: {filepath}")
        return "error"

    # 读取原始文件（无法按 UTF-8 解码的多为二进制文件，直接跳过）
    try:
        with open(filepath, "r", encoding="utf-8") as f:
            content = f.read()
    except (UnicodeDecodeError, OSError) as e:
        print(f"[跳过] 无法按 UTF-8 读取，可能不是文本文件：{filepath}（{e}）")
        return "skip"

    if BAD_DASH not in content:
        print(f"[跳过] 未检测到异常横杠：{filepath}")
        return "clean"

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
    return "fixed"


def fix_dir(dirpath: str):
    """修复 dirpath 下的其他全部文件（不递归子目录）"""
    self_path = os.path.abspath(__file__)
    entries = list(os.scandir(dirpath))  # 先取快照，避免边遍历边新增 .bak

    fixed = clean = skipped = 0
    for entry in entries:
        if not entry.is_file():
            continue
        if os.path.abspath(entry.path) == self_path:
            continue                      # 跳过脚本自身
        if entry.name.endswith(".bak"):
            continue                      # 跳过备份文件

        result = fix_file(entry.path)
        if result == "fixed":
            fixed += 1
        elif result == "clean":
            clean += 1
        else:
            skipped += 1

    print("-" * 40)
    print(f"[汇总] 目录：{dirpath}")
    print(f"       已修复 {fixed} 个，无需修改 {clean} 个，跳过 {skipped} 个")


def main():
    print("===== 异常横杠修复工具 =====")
    print("将聊天复制带来的 U+2011(‑) 替换为标准 '-'")
    print(" 1. 修复指定文件")
    print(" 2. 修复本脚本同目录下其他全部文件")
    choice = input("请选择 (1/2): ").strip()

    if choice == "1":
        filename = input("请输入待修复文件名(例如 ResultPanel.vue): ").strip().strip('"').strip("'")
        if not filename:
            print("[错误] 文件名不能为空")
            return
        # 当前目录找不到时，尝试到脚本所在目录下找
        if not os.path.isfile(filename):
            alt = os.path.join(os.path.dirname(os.path.abspath(__file__)), filename)
            if os.path.isfile(alt):
                filename = alt
        fix_file(filename)
    elif choice == "2":
        fix_dir(os.path.dirname(os.path.abspath(__file__)))
    else:
        print("[错误] 无效选择，请输入 1 或 2")


if __name__ == "__main__":
    main()