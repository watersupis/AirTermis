#!/usr/bin/env python3
"""Generate structured GitHub Release notes from commits between previous v* tag and current tag."""

from __future__ import annotations

import argparse
import pathlib
import subprocess
from collections import defaultdict

ROOT = pathlib.Path(__file__).resolve().parent.parent
REPO_URL = "https://github.com/watersupis/AirTermis"


def run_git(args: list[str]) -> tuple[int, str]:
    res = subprocess.run(
        ["git", *args],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    return res.returncode, res.stdout.strip()


def find_previous_tag(current_tag: str) -> str | None:
    code, out = run_git(
        ["describe", "--tags", "--abbrev=0", "--match", "v*", f"{current_tag}^"]
    )
    if code == 0 and out:
        return out
    return None


def read_commits(prev_tag: str | None, current_tag: str) -> list[tuple[str, str, str, str]]:
    rev_range = f"{prev_tag}..{current_tag}" if prev_tag else current_tag
    code, out = run_git(
        ["log", rev_range, "--pretty=format:%H|%h|%ad|%s", "--date=short"]
    )
    if code != 0 or not out:
        return []
    commits: list[tuple[str, str, str, str]] = []
    for line in out.splitlines():
        parts = line.split("|", 3)
        if len(parts) == 4:
            commits.append((parts[0], parts[1], parts[2], parts[3].strip()))
    return commits


def classify(subject: str) -> str:
    low = subject.lower()
    if low.startswith(("feat", "add")):
        return "feat"
    if low.startswith(("fix", "bug")):
        return "fix"
    if low.startswith(("refactor", "perf", "style", "opt")):
        return "refactor"
    return "chore"


def build_notes(current_tag: str) -> str:
    prev_tag = find_previous_tag(current_tag)
    commits = read_commits(prev_tag, current_tag)

    grouped: dict[str, list[tuple[str, str, str, str]]] = defaultdict(list)
    for item in commits:
        grouped[classify(item[3])].append(item)

    sections = [
        ("feat", "### ✨ 新功能 (Features)"),
        ("fix", "### 🐛 问题修复 (Bug Fixes)"),
        ("refactor", "### ⚡ 优化与重构 (Improvements & Refactors)"),
        ("chore", "### 📚 文档与工程 (Docs & Maintenance)"),
    ]

    lines: list[str] = [
        f"## AirTermis {current_tag}",
        "",
        "每个平台压缩包均包含 3 个原生 Rust 独立可执行文件：",
        "- `airtermis` — 完整桌面端工作台（SSH / 本地终端 / SFTP / 插件 / MCP）",
        "- `airtermis-sftp` — 独立轻量 SFTP 文件管理器（编译期剔除终端与 MCP 依赖）",
        "- `airtermis-mcp` — 无界面后台 MCP 服务器（供 Claude Code / Codex / Antigravity 调用）",
        "",
    ]

    if prev_tag:
        lines.append(f"> 以下汇总自 **{prev_tag}** 至 **{current_tag}** 之间的全部提交（共 {len(commits)} 条）：")
    else:
        lines.append(f"> 本版本为首个正式发行版，汇总截至 **{current_tag}** 的全部提交（共 {len(commits)} 条）：")
    lines.append("")

    for key, title in sections:
        items = grouped.get(key)
        if not items:
            continue
        lines.append(title)
        lines.append("")
        for full_h, short_h, date, subj in items:
            lines.append(f"- {subj} (`{date}`, [`{short_h}`]({REPO_URL}/commit/{full_h}))")
        lines.append("")

    if prev_tag:
        lines.append(f"**Full Changelog**: {REPO_URL}/compare/{prev_tag}...{current_tag}")
    else:
        lines.append(f"**Full Changelog**: {REPO_URL}/commits/{current_tag}")

    return "\n".join(lines) + "\n"


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--tag", required=True, help="Release tag name (e.g. v1.0.0)")
    parser.add_argument("--out", help="Optional output markdown file path")
    args = parser.parse_args()

    notes = build_notes(args.tag)
    if args.out:
        out_path = pathlib.Path(args.out)
        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_text(notes, encoding="utf-8")
    else:
        print(notes)


if __name__ == "__main__":
    main()
