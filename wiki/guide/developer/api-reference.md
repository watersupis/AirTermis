# Rust Crate 与 API 参考（Javadoc 风格）

> 本文档由 `scripts/gen_api_docs.py` 直接从工作区 Rust 源码的 `//!` 模块注解与 `///` 方法级文档（作用、参数、返回值）自动生成。点击下方任意 Crate 名称可进入对应的 Javadoc 风格详情页（含类型摘要、字段清单、方法摘要表与方法参数/返回值详情）。

## 工作区架构与编译期依赖边界

<div style="overflow-x:auto;margin:16px 0;">
<svg viewBox="0 0 820 270" width="100%" style="max-width:820px;height:auto;font-family:system-ui,-apple-system,sans-serif;" xmlns="http://www.w3.org/2000/svg">
  <defs><marker id="arr" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M 0 1 L 10 5 L 0 9 z" fill="#64748b"/></marker></defs>
  <!-- Column 1: Apps -->
  <rect x="10" y="18" width="195" height="52" rx="8" fill="#0f172a" stroke="#f97316" stroke-width="1.5"/>
  <text x="107" y="40" text-anchor="middle" fill="#f8fafc" font-size="13" font-weight="700">apps/airtermis</text>
  <text x="107" y="58" text-anchor="middle" fill="#94a3b8" font-size="11">Full Desktop GUI</text>
  <rect x="10" y="106" width="195" height="52" rx="8" fill="#0f172a" stroke="#0284c7" stroke-width="1.5"/>
  <text x="107" y="128" text-anchor="middle" fill="#f8fafc" font-size="13" font-weight="700">apps/airtermis-sftp</text>
  <text x="107" y="146" text-anchor="middle" fill="#94a3b8" font-size="11">Standalone SFTP (No Terminal/MCP)</text>
  <rect x="10" y="194" width="195" height="52" rx="8" fill="#0f172a" stroke="#10b981" stroke-width="1.5"/>
  <text x="107" y="216" text-anchor="middle" fill="#f8fafc" font-size="13" font-weight="700">apps/airtermis-mcp</text>
  <text x="107" y="234" text-anchor="middle" fill="#94a3b8" font-size="11">Headless MCP (No GPUI)</text>
  <!-- Column 2: UI & MCP -->
  <rect x="255" y="18" width="185" height="52" rx="8" fill="#1e293b" stroke="#38bdf8" stroke-width="1.2"/>
  <text x="347" y="40" text-anchor="middle" fill="#f8fafc" font-size="13" font-weight="600">crates/ui (full)</text>
  <text x="347" y="58" text-anchor="middle" fill="#94a3b8" font-size="11">Workspace / Panels / Modals</text>
  <rect x="255" y="106" width="185" height="52" rx="8" fill="#1e293b" stroke="#38bdf8" stroke-width="1.2"/>
  <text x="347" y="128" text-anchor="middle" fill="#f8fafc" font-size="13" font-weight="600">crates/ui (sftp-only)</text>
  <text x="347" y="146" text-anchor="middle" fill="#94a3b8" font-size="11">default-features = false</text>
  <rect x="255" y="194" width="185" height="52" rx="8" fill="#1e293b" stroke="#34d399" stroke-width="1.2"/>
  <text x="347" y="216" text-anchor="middle" fill="#f8fafc" font-size="13" font-weight="600">crates/mcp</text>
  <text x="347" y="234" text-anchor="middle" fill="#94a3b8" font-size="11">Axum HTTP + Dedicated Runtime</text>
  <!-- Column 3: Domain Crates -->
  <rect x="490" y="10" width="145" height="40" rx="6" fill="#1e293b" stroke="#475569"/>
  <text x="562" y="34" text-anchor="middle" fill="#e2e8f0" font-size="12" font-weight="600">crates/ui-kit</text>
  <rect x="490" y="62" width="145" height="40" rx="6" fill="#1e293b" stroke="#475569"/>
  <text x="562" y="86" text-anchor="middle" fill="#e2e8f0" font-size="12" font-weight="600">crates/terminal</text>
  <rect x="490" y="114" width="145" height="40" rx="6" fill="#1e293b" stroke="#475569"/>
  <text x="562" y="138" text-anchor="middle" fill="#e2e8f0" font-size="12" font-weight="600">crates/plugins</text>
  <rect x="490" y="166" width="145" height="40" rx="6" fill="#1e293b" stroke="#475569"/>
  <text x="562" y="190" text-anchor="middle" fill="#e2e8f0" font-size="12" font-weight="600">crates/ssh (SSH+SFTP)</text>
  <rect x="490" y="218" width="145" height="40" rx="6" fill="#1e293b" stroke="#475569"/>
  <text x="562" y="242" text-anchor="middle" fill="#e2e8f0" font-size="12" font-weight="600">crates/storage</text>
  <!-- Column 4: Core & Plugin API -->
  <rect x="680" y="34" width="128" height="64" rx="8" fill="#0f172a" stroke="#a855f7" stroke-width="1.4"/>
  <text x="744" y="60" text-anchor="middle" fill="#f8fafc" font-size="12" font-weight="700">crates/plugin-api</text>
  <text x="744" y="78" text-anchor="middle" fill="#94a3b8" font-size="10.5">Manifest / Slots (serde)</text>
  <rect x="680" y="122" width="128" height="106" rx="8" fill="#0f172a" stroke="#f97316" stroke-width="1.5"/>
  <text x="744" y="162" text-anchor="middle" fill="#f8fafc" font-size="13" font-weight="700">crates/core</text>
  <text x="744" y="182" text-anchor="middle" fill="#94a3b8" font-size="10.5">Config / Theme / i18n</text>
  <text x="744" y="198" text-anchor="middle" fill="#94a3b8" font-size="10.5">Shells / Startup</text>
  <!-- Arrows -->
  <line x1="205" y1="44" x2="253" y2="44" stroke="#64748b" stroke-width="1.4" marker-end="url(#arr)"/>
  <line x1="205" y1="132" x2="253" y2="132" stroke="#64748b" stroke-width="1.4" marker-end="url(#arr)"/>
  <line x1="205" y1="220" x2="253" y2="220" stroke="#64748b" stroke-width="1.4" marker-end="url(#arr)"/>
  <line x1="347" y1="70" x2="347" y2="192" stroke="#64748b" stroke-width="1.1" stroke-dasharray="4 3" marker-end="url(#arr)"/>
  <line x1="440" y1="34" x2="488" y2="30" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>
  <line x1="440" y1="48" x2="488" y2="82" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>
  <line x1="440" y1="58" x2="488" y2="132" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>
  <line x1="440" y1="126" x2="488" y2="38" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>
  <line x1="440" y1="138" x2="488" y2="184" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>
  <line x1="440" y1="146" x2="488" y2="234" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>
  <line x1="440" y1="214" x2="488" y2="190" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>
  <line x1="440" y1="226" x2="488" y2="238" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>
  <line x1="635" y1="128" x2="678" y2="72" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>
  <line x1="635" y1="30" x2="678" y2="140" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>
  <line x1="635" y1="84" x2="678" y2="154" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>
  <line x1="635" y1="186" x2="678" y2="176" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>
  <line x1="635" y1="238" x2="678" y2="198" stroke="#64748b" stroke-width="1.2" marker-end="url(#arr)"/>
</svg>
</div>

## Crate 文档索引（Package Index）

| 层级 | Crate（点击进入详情） | 路径 | 模块数 | 公开类型 | 公开方法 |
| :--- | :--- | :--- | ---: | ---: | ---: |
| 核心基础层 | [`airtermis-core`](./api/airtermis-core) | `crates/core` | 7 | 22 | 27 |
| 核心基础层 | [`airtermis-plugin-api`](./api/airtermis-plugin-api) | `crates/plugin-api` | 1 | 8 | 1 |
| 核心基础层 | [`airtermis-storage`](./api/airtermis-storage) | `crates/storage` | 1 | 2 | 24 |
| 核心基础层 | [`airtermis-ssh`](./api/airtermis-ssh) | `crates/ssh` | 4 | 10 | 49 |
| 核心基础层 | [`airtermis-terminal`](./api/airtermis-terminal) | `crates/terminal` | 4 | 3 | 25 |
| 核心基础层 | [`airtermis-mcp`](./api/airtermis-mcp) | `crates/mcp` | 1 | 1 | 4 |
| 核心基础层 | [`airtermis-plugins`](./api/airtermis-plugins) | `crates/plugins` | 1 | 0 | 13 |
| 桌面 UI 与组件库层 | [`airtermis-ui-kit`](./api/airtermis-ui-kit) | `crates/ui-kit` | 6 | 4 | 38 |
| 桌面 UI 与组件库层 | [`airtermis-ui`](./api/airtermis-ui) | `crates/ui` | 46 | 6 | 19 |
| 内置与外置插件 | [`airtermis-plugin-sftp`](./api/airtermis-plugin-sftp) | `plugins/builtin/sftp` | 1 | 1 | 0 |
| 内置与外置插件 | [`airtermis-plugin-tunnels`](./api/airtermis-plugin-tunnels) | `plugins/builtin/tunnels` | 1 | 1 | 0 |
| 内置与外置插件 | [`airtermis-plugin-mcp`](./api/airtermis-plugin-mcp) | `plugins/builtin/mcp` | 1 | 1 | 0 |
| 内置与外置插件 | [`airtermis-plugin-host-monitor`](./api/airtermis-plugin-host-monitor) | `plugins/external/host-monitor` | 1 | 2 | 1 |
| 内置与外置插件 | [`airtermis-plugin-process-manager`](./api/airtermis-plugin-process-manager) | `plugins/external/process-manager` | 1 | 3 | 4 |
| 内置与外置插件 | [`airtermis-plugin-docker-manager`](./api/airtermis-plugin-docker-manager) | `plugins/external/docker-manager` | 1 | 3 | 5 |
| 可执行程序入口 | [`airtermis`](./api/airtermis) | `apps/airtermis` | 1 | 0 | 0 |
| 可执行程序入口 | [`airtermis-sftp`](./api/airtermis-sftp) | `apps/airtermis-sftp` | 1 | 0 | 0 |
| 可执行程序入口 | [`airtermis-mcp-server`](./api/airtermis-mcp-server) | `apps/airtermis-mcp` | 1 | 0 | 0 |

## 重新生成与本地 Rustdoc

```bash
# 重新从源码 //! 和 /// 注解生成全部中英文 Wiki API 页面
python3 scripts/gen_api_docs.py

# 也可直接运行 Rust 官方 Rustdoc 离线浏览
cargo doc --workspace --no-deps --open
```
