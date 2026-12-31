#!/usr/bin/env python3
"""Auto-generate bilingual VitePress Release Notes from Git commit history."""

from __future__ import annotations

import pathlib
import re
import subprocess
from collections import defaultdict

ROOT = pathlib.Path(__file__).resolve().parent.parent
REPO_URL = "https://github.com/watersupis/AirTermis"


def read_workspace_version() -> str:
    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'(?m)^version\s*=\s*"([^"]+)"', cargo)
    return m.group(1) if m else "1.0.0"


def read_git_commits() -> list[tuple[str, str, str, str]]:
    """Return list of (full_hash, short_hash, date, subject) from git log."""
    res = subprocess.run(
        ["git", "log", "--pretty=format:%H|%h|%ad|%s", "--date=short", "-n", "100"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    if res.returncode != 0:
        return []
    commits: list[tuple[str, str, str, str]] = []
    for line in res.stdout.splitlines():
        parts = line.split("|", 3)
        if len(parts) == 4:
            commits.append((parts[0], parts[1], parts[2], parts[3].strip()))
    return commits


def classify_commit(subject: str) -> str:
    low = subject.lower()
    if low.startswith(("feat", "add")):
        return "feat"
    if low.startswith(("fix", "bug")):
        return "fix"
    if low.startswith(("refactor", "perf", "style", "opt")):
        return "refactor"
    return "chore"


def render_page(is_zh: bool, version: str, commits: list[tuple[str, str, str, str]]) -> str:
    out: list[str] = []
    if is_zh:
        out.append("# 版本更新记录")
        out.append("")
        out.append(
            f"> 当前版本：**v{version}** · 本页面由 `scripts/gen_releases_wiki.py` 在每次提交推送时自动从 Git 提交记录生成。"
        )
        out.append("")
        out.append("## 最新发布版本")
        out.append("")
        out.append(
            f"- **AirTermis v{version}** — 原生 Rust + GPUI 0.3 桌面端 SSH / SFTP / MCP 终端工作台，支持独立打包 `airtermis.exe`、`airtermis-sftp.exe`、`airtermis-mcp.exe`。"
        )
        out.append(f"- 前往 [GitHub Releases]({REPO_URL}/releases) 下载预编译安装包或查看发行说明。")
        out.append("")
        out.append("## 提交更新历史（自动同步）")
        out.append("")
        cat_labels = {
            "feat": "✨ 新功能",
            "fix": "🐛 问题修复",
            "refactor": "⚡ 优化与重构",
            "chore": "📚 文档与工程",
        }
    else:
        out.append("# Release Notes")
        out.append("")
        out.append(
            f"> Current version: **v{version}** · Automatically generated from Git commit history by `scripts/gen_releases_wiki.py` on every push."
        )
        out.append("")
        out.append("## Latest Release")
        out.append("")
        out.append(
            f"- **AirTermis v{version}** — Native Rust + GPUI 0.3 desktop SSH / SFTP / MCP workbench with standalone `airtermis`, `airtermis-sftp`, and `airtermis-mcp` binaries."
        )
        out.append(f"- Visit [GitHub Releases]({REPO_URL}/releases) for prebuilt binaries and release artifacts.")
        out.append("")
        out.append("## Commit History (Auto-Synced)")
        out.append("")
        cat_labels = {
            "feat": "✨ Features",
            "fix": "🐛 Bug Fixes",
            "refactor": "⚡ Improvements & Refactors",
            "chore": "📚 Docs & Maintenance",
        }

    if not commits:
        out.append("_暂无 Git 提交记录。_" if is_zh else "_No Git commits found._")
        return "\n".join(out) + "\n"

    by_date: dict[str, list[tuple[str, str, str, str]]] = defaultdict(list)
    for item in commits:
        by_date[item[2]].append(item)

    for date in sorted(by_date.keys(), reverse=True):
        day_commits = by_date[date]
        out.append(f"### {date}")
        out.append("")
        grouped: dict[str, list[tuple[str, str, str]]] = defaultdict(list)
        for full_h, short_h, _d, subj in day_commits:
            grouped[classify_commit(subj)].append((full_h, short_h, subj))
        for cat in ("feat", "fix", "refactor", "chore"):
            entries = grouped.get(cat)
            if not entries:
                continue
            out.append(f"**{cat_labels[cat]}**")
            out.append("")
            for full_h, short_h, subj in entries:
                out.append(f"- {subj} ([`{short_h}`]({REPO_URL}/commit/{full_h}))")
            out.append("")

    return "\n".join(out) + "\n"


def main() -> None:
    version = read_workspace_version()
    commits = read_git_commits()

    zh_path = ROOT / "wiki" / "guide" / "user" / "releases.md"
    en_path = ROOT / "wiki" / "en" / "guide" / "user" / "releases.md"
    zh_path.parent.mkdir(parents=True, exist_ok=True)
    en_path.parent.mkdir(parents=True, exist_ok=True)

    zh_path.write_text(render_page(True, version, commits), encoding="utf-8")
    en_path.write_text(render_page(False, version, commits), encoding="utf-8")
    print(f"Generated releases wiki (v{version}, {len(commits)} commits) -> zh & en")


if __name__ == "__main__":
    main()
