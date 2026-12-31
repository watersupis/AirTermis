#!/usr/bin/env python3
"""Generate Javadoc-style VitePress API Reference pages directly from Rust //! and /// doc comments.

Generates:
- wiki/guide/developer/api-reference.md       (Chinese Overview & Package Index)
- wiki/guide/developer/api/<crate>.md         (Chinese Javadoc-style per-crate API pages)
- wiki/en/guide/developer/api-reference.md    (English Overview & Package Index)
- wiki/en/guide/developer/api/<crate>.md      (English Javadoc-style per-crate API pages)

Usage:
    python3 scripts/gen_api_docs.py
"""

from __future__ import annotations

import re
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

CRATE_GROUPS = [
    (
        "核心基础层",
        "Core Layer",
        [
            "crates/core",
            "crates/plugin-api",
            "crates/storage",
            "crates/ssh",
            "crates/terminal",
            "crates/mcp",
            "crates/plugins",
        ],
    ),
    (
        "桌面 UI 与组件库层",
        "Desktop UI & Component Kit",
        [
            "crates/ui-kit",
            "crates/ui",
        ],
    ),
    (
        "内置与外置插件",
        "Built-in & External Plugins",
        [
            "plugins/builtin/sftp",
            "plugins/builtin/tunnels",
            "plugins/builtin/mcp",
            "plugins/external/host-monitor",
            "plugins/external/process-manager",
            "plugins/external/docker-manager",
        ],
    ),
    (
        "可执行程序入口",
        "Executable Binaries",
        [
            "apps/airtermis",
            "apps/airtermis-sftp",
            "apps/airtermis-mcp",
        ],
    ),
]

PUB_TYPE_RE = re.compile(r"^pub\s+(struct|enum|trait)\s+([A-Za-z0-9_]+)")
IMPL_RE = re.compile(r"^impl(?:<[^>]*>)?\s+(?:[A-Za-z0-9_:<>]+\s+for\s+)?([A-Za-z0-9_]+)")
PUB_FN_RE = re.compile(r"^(\s*)pub\s+(?:async\s+)?(?:const\s+)?(?:unsafe\s+)?fn\s+([A-Za-z0-9_]+)")
PUB_FIELD_RE = re.compile(r"^\s+pub\s+([A-Za-z0-9_]+)\s*:\s*([^,]+)")


@dataclass
class MethodDoc:
    owner: str  # "" for free function, else struct/enum/trait name
    name: str
    signature: str
    summary: str
    params: list[tuple[str, str]]
    returns: str
    rel_file: str
    line: int


@dataclass
class TypeDoc:
    kind: str  # struct | enum | trait
    name: str
    summary: str
    fields: list[tuple[str, str]]
    rel_file: str
    line: int


@dataclass
class CrateInfo:
    group_zh: str
    group_en: str
    name: str
    rel_dir: str
    version: str
    modules: list[tuple[str, int, str]] = field(default_factory=list)
    types: list[TypeDoc] = field(default_factory=list)
    methods: list[MethodDoc] = field(default_factory=list)


def read_crate_meta(crate_dir: Path) -> tuple[str, str]:
    toml = (crate_dir / "Cargo.toml").read_text(encoding="utf-8")
    name_m = re.search(r'^name\s*=\s*"([^"]+)"', toml, re.M)
    ver_m = re.search(r'^version\s*=\s*"([^"]+)"', toml, re.M)
    return (name_m.group(1) if name_m else crate_dir.name), (ver_m.group(1) if ver_m else "1.0.0")


def extract_full_sig(lines: list[str], start_idx: int) -> str:
    buf: list[str] = []
    depth = 0
    seen_paren = False
    for j in range(start_idx, min(start_idx + 25, len(lines))):
        s = lines[j].strip()
        buf.append(s)
        for ch in s:
            if ch == "(":
                depth += 1
                seen_paren = True
            elif ch == ")":
                depth -= 1
            elif ch in "{;" and seen_paren and depth == 0:
                raw = " ".join(buf)
                return raw.split("{", 1)[0].rstrip(";").strip()
    return " ".join(buf).split("{", 1)[0].rstrip(";").strip()


def parse_params_and_ret(sig: str) -> tuple[list[tuple[str, str]], str]:
    p_start = sig.find("(")
    if p_start == -1:
        return [], ""
    depth = 0
    p_end = -1
    for idx in range(p_start, len(sig)):
        if sig[idx] == "(":
            depth += 1
        elif sig[idx] == ")":
            depth -= 1
            if depth == 0:
                p_end = idx
                break
    raw_params = sig[p_start + 1 : p_end].strip() if p_end != -1 else ""
    params: list[str] = []
    cur: list[str] = []
    d = 0
    for ch in raw_params:
        if ch in "(<[":
            d += 1
            cur.append(ch)
        elif ch in ")>]":
            d -= 1
            cur.append(ch)
        elif ch == "," and d == 0:
            item = "".join(cur).strip()
            if item:
                params.append(item)
            cur = []
        else:
            cur.append(ch)
    if cur:
        item = "".join(cur).strip()
        if item:
            params.append(item)

    clean_params: list[tuple[str, str]] = []
    for p in params:
        if p in ("&self", "&mut self", "self", "mut self"):
            continue
        if ":" in p:
            pname, ptype = p.split(":", 1)
            pname = pname.strip().lstrip("mut ").strip()
            clean_params.append((pname, ptype.strip()))

    ret = ""
    if p_end != -1 and "->" in sig[p_end + 1 :]:
        after = sig[p_end + 1 :].split("->", 1)[1]
        for stop in [" where ", "{", ";"]:
            if stop in after:
                after = after.split(stop, 1)[0]
        ret = after.strip()
    return clean_params, ret


def parse_doc_summary(doc_lines: list[str]) -> str:
    summary_lines: list[str] = []
    for l in doc_lines:
        if l.startswith("# "):
            break
        if l:
            summary_lines.append(l)
    return " ".join(summary_lines).strip()


def parse_rs_file(path: Path, rel_path: str) -> tuple[str, int, list[TypeDoc], list[MethodDoc]]:
    lines = path.read_text(encoding="utf-8").splitlines()
    mod_docs: list[str] = []
    types: list[TypeDoc] = []
    methods: list[MethodDoc] = []
    pending_docs: list[str] = []
    current_owner = ""
    brace_depth = 0
    owner_depth = -1

    for i, line in enumerate(lines):
        stripped = line.strip()
        if stripped.startswith("//!"):
            mod_docs.append(stripped[3:].strip())
            continue
        if stripped.startswith("///"):
            pending_docs.append(stripped[3:].strip())
            continue
        if stripped.startswith("#["):
            continue

        # Track impl/trait owner block
        im = IMPL_RE.match(line)
        if im and brace_depth == 0:
            current_owner = im.group(1)
            owner_depth = 0
            pending_docs.clear()

        tm = PUB_TYPE_RE.match(line)
        if tm and brace_depth == 0:
            kind, tname = tm.group(1), tm.group(2)
            summary = parse_doc_summary(pending_docs)
            fields: list[tuple[str, str]] = []
            if kind == "struct" and "{" in line:
                for j in range(i + 1, min(i + 80, len(lines))):
                    if lines[j].strip().startswith("}"):
                        break
                    fm = PUB_FIELD_RE.match(lines[j])
                    if fm:
                        fields.append((fm.group(1), fm.group(2).strip()))
            elif kind == "enum" and "{" in line:
                for j in range(i + 1, min(i + 80, len(lines))):
                    s2 = lines[j].strip()
                    if s2.startswith("}"):
                        break
                    if s2 and not s2.startswith("//") and not s2.startswith("#["):
                        vname = re.split(r"[\s({,=]", s2, 1)[0]
                        if vname and vname[0].isupper():
                            fields.append((vname, "variant"))
            types.append(TypeDoc(kind, tname, summary, fields, rel_path, i + 1))
            if kind == "trait":
                current_owner = tname
                owner_depth = 0
            pending_docs.clear()

        fm = PUB_FN_RE.match(line)
        if fm:
            indent, fname = fm.group(1), fm.group(2)
            owner = current_owner if len(indent) > 0 and current_owner else ""
            sig = extract_full_sig(lines, i)
            params, ret = parse_params_and_ret(sig)
            summary = parse_doc_summary(pending_docs)
            methods.append(MethodDoc(owner, fname, sig, summary, params, ret, rel_path, i + 1))
            pending_docs.clear()
        elif stripped != "" and not tm and not im:
            pending_docs.clear()

        brace_depth += line.count("{") - line.count("}")
        if brace_depth <= 0:
            brace_depth = 0
            if owner_depth == 0:
                current_owner = ""
                owner_depth = -1

    return " ".join(mod_docs).strip(), len(lines), types, methods


def collect_crates() -> list[CrateInfo]:
    result: list[CrateInfo] = []
    for zh_g, en_g, rel_dirs in CRATE_GROUPS:
        for rel_dir in rel_dirs:
            cdir = ROOT / rel_dir
            if not cdir.exists():
                continue
            name, ver = read_crate_meta(cdir)
            info = CrateInfo(zh_g, en_g, name, rel_dir, ver)
            for rf in sorted((cdir / "src").rglob("*.rs")):
                rel_p = rf.relative_to(ROOT).as_posix()
                mdoc, nlines, types, methods = parse_rs_file(rf, rel_p)
                info.modules.append((rel_p, nlines, mdoc))
                info.types.extend(types)
                info.methods.extend(methods)
            result.append(info)
    return result


def esc(s: str) -> str:
    return s.replace("|", "\\|")


def render_crate_javadoc(c: CrateInfo, lang: str) -> str:
    is_zh = lang == "zh"
    out: list[str] = []
    back_link = "../api-reference"
    out.append(f"# `{c.name}` API 参考" if is_zh else f"# `{c.name}` API Reference")
    out.append("")
    out.append(
        f"> 路径：`{c.rel_dir}` · 版本：`v{c.version}` · [← 返回总览]({back_link})"
        if is_zh
        else f"> Path: `{c.rel_dir}` · Version: `v{c.version}` · [← Back to Overview]({back_link})"
    )
    out.append("")

    # 1. Module Summary
    out.append("## 模块清单（Package / Module Summary）" if is_zh else "## Module Summary")
    out.append("")
    out.append("| 模块文件 | 行数 | 职责说明 (`//!`) |" if is_zh else "| Module | Lines | Description (`//!`) |")
    out.append("| :--- | ---: | :--- |")
    for rel_p, nlines, mdoc in c.modules:
        safe = (mdoc or "—").replace("|", "\\|")
        out.append(f"| `{rel_p}` | {nlines} | {safe} |")
    out.append("")

    # 2. Type Summary (Structs / Enums / Traits)
    if c.types:
        out.append("## 类型摘要（Class / Struct / Enum / Trait Summary）" if is_zh else "## Type Summary")
        out.append("")
        out.append("| 类型 | 名称 | 定义位置 | 说明 |" if is_zh else "| Kind | Name | Source | Description |")
        out.append("| :--- | :--- | :--- | :--- |")
        for t in c.types:
            short = t.rel_file.split("/src/", 1)[-1]
            safe = (t.summary or "—").replace("|", "\\|")
            out.append(f"| `{t.kind}` | **`{t.name}`** | `{short}:{t.line}` | {safe} |")
        out.append("")

        # Struct field details
        detailed_types = [t for t in c.types if t.fields]
        if detailed_types:
            out.append("## 字段与枚举变体（Field / Variant Summary）" if is_zh else "## Field & Variant Summary")
            out.append("")
            for t in detailed_types:
                out.append(f"### `{t.kind} {t.name}`")
                if t.summary:
                    out.append(f"\n{t.summary}")
                out.append("")
                out.append("| 字段 / 变体 | 类型 |" if is_zh else "| Field / Variant | Type |")
                out.append("| :--- | :--- |")
                for fn, ft in t.fields:
                    out.append(f"| `{fn}` | `{esc(ft)}` |")
                out.append("")

    # 3. Method Summary Table (Javadoc-style)
    if c.methods:
        seen_anchors: dict[str, int] = {}
        method_anchors: list[str] = []
        for m in c.methods:
            base = f"{m.owner.lower()}-{m.name.lower()}" if m.owner else m.name.lower()
            count = seen_anchors.get(base, 0) + 1
            seen_anchors[base] = count
            method_anchors.append(base if count == 1 else f"{base}-{count}")

        out.append("## 方法摘要（Method Summary）" if is_zh else "## Method Summary")
        out.append("")
        out.append("| 所属类型 | 方法 | 返回值 | 作用说明 |" if is_zh else "| Owner | Method | Returns | Summary |")
        out.append("| :--- | :--- | :--- | :--- |")
        for m, anchor in zip(c.methods, method_anchors):
            owner_lbl = f"`{m.owner}`" if m.owner else ("*模块函数*" if is_zh else "*free fn*")
            ret_lbl = f"`{m.returns}`" if m.returns else "`()`"
            safe = (m.summary or "—").replace("|", "\\|")
            out.append(f"| {owner_lbl} | [`{m.name}`](#{anchor}) | {esc(ret_lbl)} | {safe} |")
        out.append("")

        # 4. Method Detail (Javadoc-style with Signature, Parameters, Returns)
        out.append("## 方法详情（Method Detail）" if is_zh else "## Method Detail")
        out.append("")
        for m, anchor in zip(c.methods, method_anchors):
            full_name = f"{m.owner}::{m.name}" if m.owner else m.name
            short = m.rel_file.split("/src/", 1)[-1]
            out.append(f"### `{full_name}` {{#{anchor}}}")
            out.append("")
            out.append("```rust")
            out.append(m.signature)
            out.append("```")
            out.append("")
            if m.summary:
                out.append(f"- **作用**：{m.summary}" if is_zh else f"- **Description**: {m.summary}")
            out.append(f"- **源码**：`{short}:{m.line}`" if is_zh else f"- **Source**: `{short}:{m.line}`")
            if m.params:
                out.append("")
                out.append("| 参数 | 类型 |" if is_zh else "| Parameter | Type |")
                out.append("| :--- | :--- |")
                for pname, ptype in m.params:
                    out.append(f"| `{pname}` | `{esc(ptype)}` |")
            if m.returns:
                out.append("")
                out.append(f"- **返回值**：`{m.returns}`" if is_zh else f"- **Returns**: `{m.returns}`")
            out.append("")
            out.append("---")
            out.append("")

    return "\n".join(out)


def render_overview(crates: list[CrateInfo], lang: str) -> str:
    is_zh = lang == "zh"
    out: list[str] = []
    if is_zh:
        out.append("# Rust Crate 与 API 参考（Javadoc 风格）")
        out.append("")
        out.append("> 本文档由 `scripts/gen_api_docs.py` 直接从工作区 Rust 源码的 `//!` 模块注解与 `///` 方法级文档（作用、参数、返回值）自动生成。点击下方任意 Crate 名称可进入对应的 Javadoc 风格详情页（含类型摘要、字段清单、方法摘要表与方法参数/返回值详情）。")
        out.append("")
        out.append("## 工作区架构与编译期依赖边界")
    else:
        out.append("# Rust Crate & API Reference (Javadoc Style)")
        out.append("")
        out.append("> Auto-generated by `scripts/gen_api_docs.py` directly from `//!` module docs and `///` method-level annotations (summary, parameters, return values). Click any crate below for its Javadoc-style reference page.")
        out.append("")
        out.append("## Workspace Architecture & Compile-Time Boundaries")

    out.append("")
    out.append('<div style="overflow-x:auto;margin:16px 0;">')
    out.append('<svg viewBox="0 0 820 270" width="100%" style="max-width:820px;height:auto;font-family:system-ui,-apple-system,sans-serif;" xmlns="http://www.w3.org/2000/svg">')
    out.append('  <defs><marker id="arr" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M 0 1 L 10 5 L 0 9 z" fill="#64748b"/></marker></defs>')
    out.append('  <!-- Column 1: Apps -->')
    out.append('  <rect x="10" y="18" width="195" height="52" rx="8" fill="#0f172a" stroke="#f97316" stroke-width="1.5"/>')
    out.append('  <text x="107" y="40" text-anchor="middle" fill="#f8fafc" font-size="13" font-weight="700">apps/airtermis</text>')
    out.append('  <text x="107" y="58" text-anchor="middle" fill="#94a3b8" font-size="11">Full Desktop GUI</text>')
    out.append('  <rect x="10" y="106" width="195" height="52" rx="8" fill="#0f172a" stroke="#0284c7" stroke-width="1.5"/>')
    out.append('  <text x="107" y="128" text-anchor="middle" fill="#f8fafc" font-size="13" font-weight="700">apps/airtermis-sftp</text>')
    out.append('  <text x="107" y="146" text-anchor="middle" fill="#94a3b8" font-size="11">Standalone SFTP (No Terminal/MCP)</text>')
    out.append('  <rect x="10" y="194" width="195" height="52" rx="8" fill="#0f172a" stroke="#10b981" stroke-width="1.5"/>')
    out.append('  <text x="107" y="216" text-anchor="middle" fill="#f8fafc" font-size="13" font-weight="700">apps/airtermis-mcp</text>')
    out.append('  <text x="107" y="234" text-anchor="middle" fill="#94a3b8" font-size="11">Headless MCP (No GPUI)</text>')
    out.append('  <!-- Column 2: UI & MCP -->')
    out.append('  <rect x="255" y="18" width="185" height="52" rx="8" fill="#1e293b" stroke="#38bdf8" stroke-width="1.2"/>')
    out.append('  <text x="347" y="40" text-anchor="middle" fill="#f8fafc" font-size="13" font-weight="600">crates/ui (full)</text>')
    out.append('  <text x="347" y="58" text-anchor="middle" fill="#94a3b8" font-size="11">Workspace / Panels / Modals</text>')
    out.append('  <rect x="255" y="106" width="185" height="52" rx="8" fill="#1e293b" stroke="#38bdf8" stroke-width="1.2"/>')
    out.append('  <text x="347" y="128" text-anchor="middle" fill="#f8fafc" font-size="13" font-weight="600">crates/ui (sftp-only)</text>')
    out.append('  <text x="347" y="146" text-anchor="middle" fill="#94a3b8" font-size="11">default-features = false</text>')
    out.append('  <rect x="255" y="194" width="185" height="52" rx="8" fill="#1e293b" stroke="#34d399" stroke-width="1.2"/>')
    out.append('  <text x="347" y="216" text-anchor="middle" fill="#f8fafc" font-size="13" font-weight="600">crates/mcp</text>')
    out.append('  <text x="347" y="234" text-anchor="middle" fill="#94a3b8" font-size="11">Axum HTTP + Dedicated Runtime</text>')
    out.append('  <!-- Column 3: Domain Crates -->')
    out.append('  <rect x="490" y="10" width="145" height="40" rx="6" fill="#1e293b" stroke="#475569"/>')
    out.append('  <text x="562" y="34" text-anchor="middle" fill="#e2e8f0" font-size="12" font-weight="600">crates/ui-kit</text>')
    out.append('  <rect x="490" y="62" width="145" height="40" rx="6" fill="#1e293b" stroke="#475569"/>')
    out.append('  <text x="562" y="86" text-anchor="middle" fill="#e2e8f0" font-size="12" font-weight="600">crates/terminal</text>')
    out.append('  <rect x="490" y="114" width="145" height="40" rx="6" fill="#1e293b" stroke="#475569"/>')
    out.append('  <text x="562" y="138" text-anchor="middle" fill="#e2e8f0" font-size="12" font-weight="600">crates/plugins</text>')
    out.append('  <rect x="490" y="166" width="145" height="40" rx="6" fill="#1e293b" stroke="#475569"/>')
    out.append('  <text x="562" y="190" text-anchor="middle" fill="#e2e8f0" font-size="12" font-weight="600">crates/ssh (SSH+SFTP)</text>')
    out.append('  <rect x="490" y="218" width="145" height="40" rx="6" fill="#1e293b" stroke="#475569"/>')
    out.append('  <text x="562" y="242" text-anchor="middle" fill="#e2e8f0" font-size="12" font-weight="600">crates/storage</text>')
    out.append('  <!-- Column 4: Core & Plugin API -->')
    out.append('  <rect x="680" y="34" width="128" height="64" rx="8" fill="#0f172a" stroke="#a855f7" stroke-width="1.4"/>')
    out.append('  <text x="744" y="60" text-anchor="middle" fill="#f8fafc" font-size="12" font-weight="700">crates/plugin-api</text>')
    out.append('  <text x="744" y="78" text-anchor="middle" fill="#94a3b8" font-size="10.5">Manifest / Slots (serde)</text>')
    out.append('  <rect x="680" y="122" width="128" height="106" rx="8" fill="#0f172a" stroke="#f97316" stroke-width="1.5"/>')
    out.append('  <text x="744" y="162" text-anchor="middle" fill="#f8fafc" font-size="13" font-weight="700">crates/core</text>')
    out.append('  <text x="744" y="182" text-anchor="middle" fill="#94a3b8" font-size="10.5">Config / Theme / i18n</text>')
    out.append('  <text x="744" y="198" text-anchor="middle" fill="#94a3b8" font-size="10.5">Shells / Startup</text>')
    out.append('  <!-- Arrows -->')
    out.append('  <line x1="205" y1="44" x2="253" y2="44" stroke="#64748b" stroke-width="1.4" marker-end="url(#arr)"/>')
    out.append('  <line x1="205" y1="132" x2="253" y2="132" stroke="#64748b" stroke-width="1.4" marker-end="url(#arr)"/>')
    out.append('  <line x1="205" y1="220" x2="253" y2="220" stroke="#64748b" stroke-width="1.4" marker-end="url(#arr)"/>')
    out.append('  <line x1="347" y1="70" x2="347" y2="192" stroke="#64748b" stroke-width="1.1" stroke-dasharray="4 3" marker-end="url(#arr)"/>')
    out.append('  <line x1="440" y1="34" x2="488" y2="30" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>')
    out.append('  <line x1="440" y1="48" x2="488" y2="82" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>')
    out.append('  <line x1="440" y1="58" x2="488" y2="132" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>')
    out.append('  <line x1="440" y1="126" x2="488" y2="38" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>')
    out.append('  <line x1="440" y1="138" x2="488" y2="184" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>')
    out.append('  <line x1="440" y1="146" x2="488" y2="234" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>')
    out.append('  <line x1="440" y1="214" x2="488" y2="190" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>')
    out.append('  <line x1="440" y1="226" x2="488" y2="238" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>')
    out.append('  <line x1="635" y1="128" x2="678" y2="72" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>')
    out.append('  <line x1="635" y1="30" x2="678" y2="140" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>')
    out.append('  <line x1="635" y1="84" x2="678" y2="154" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>')
    out.append('  <line x1="635" y1="186" x2="678" y2="176" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>')
    out.append('  <line x1="635" y1="238" x2="678" y2="198" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>')
    out.append('</svg>')
    out.append('</div>')
    out.append("")

    if is_zh:
        out.append("## Crate 文档索引（Package Index）")
        out.append("")
        out.append("| 层级 | Crate（点击进入详情） | 路径 | 模块数 | 公开类型 | 公开方法 |")
        out.append("| :--- | :--- | :--- | ---: | ---: | ---: |")
    else:
        out.append("## Crate Package Index")
        out.append("")
        out.append("| Layer | Crate (Click for Details) | Path | Modules | Public Types | Public Methods |")
        out.append("| :--- | :--- | :--- | ---: | ---: | ---: |")

    for c in crates:
        grp = c.group_zh if is_zh else c.group_en
        out.append(
            f"| {grp} | [`{c.name}`](./api/{c.name}) | `{c.rel_dir}` | {len(c.modules)} | {len(c.types)} | {len(c.methods)} |"
        )

    out.append("")
    if is_zh:
        out.append("## 重新生成与本地 Rustdoc")
        out.append("")
        out.append("```bash")
        out.append("# 重新从源码 //! 和 /// 注解生成全部中英文 Wiki API 页面")
        out.append("python3 scripts/gen_api_docs.py")
        out.append("")
        out.append("# 也可直接运行 Rust 官方 Rustdoc 离线浏览")
        out.append("cargo doc --workspace --no-deps --open")
        out.append("```")
    else:
        out.append("## Regenerating & Local Rustdoc")
        out.append("")
        out.append("```bash")
        out.append("# Regenerate all bilingual Javadoc-style Wiki API pages")
        out.append("python3 scripts/gen_api_docs.py")
        out.append("")
        out.append("# Or browse native Rustdoc locally")
        out.append("cargo doc --workspace --no-deps --open")
        out.append("```")
    out.append("")
    return "\n".join(out)


def main() -> None:
    crates = collect_crates()
    for lang, base_dir in [
        ("zh", ROOT / "wiki/guide/developer"),
        ("en", ROOT / "wiki/en/guide/developer"),
    ]:
        api_dir = base_dir / "api"
        api_dir.mkdir(parents=True, exist_ok=True)
        (base_dir / "api-reference.md").write_text(render_overview(crates, lang), encoding="utf-8")
        for c in crates:
            (api_dir / f"{c.name}.md").write_text(render_crate_javadoc(c, lang), encoding="utf-8")
    print(f"Generated Javadoc-style API reference for {len(crates)} crates (ZH + EN)!")


if __name__ == "__main__":
    main()
