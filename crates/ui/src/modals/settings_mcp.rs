//! MCP 设置分页（端口、绑定地址、认证 Token、服务启停与客户端配置示例）。

use super::*;

impl AirTermisWorkspace {
    pub(super) fn render_settings_mcp(
        &self,
        theme: &AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let running = self.mcp_handle.is_some();
        let bind_host = &self.settings.mcp.host;
        let port = self.settings.mcp.port;
        let allow_lan = bind_host == "0.0.0.0";
        let local_url = format!("http://127.0.0.1:{port}/mcp");
        let status_addr = format!("{bind_host}:{port} ({local_url})");
        let tok_raw = self.settings.mcp.token.clone();
        let tok_disp = if self.mcp_token_visible {
            tok_raw.clone()
        } else {
            mask_secret_token(&tok_raw)
        };
        let tok_for_copy = tok_raw.clone();
        let snippet = format!(
            "{{\n  \"mcpServers\": {{\n    \"hypershell\": {{\n      \"serverUrl\": \"{local_url}\",\n      \"headers\": {{ \"Authorization\": \"Bearer {tok_raw}\" }}\n    }}\n  }}\n}}"
        );
        let snippet_for_copy = snippet.clone();

        let mcp_chk_row = |id: &'static str, title: &str, desc: &str, checked: bool| {
            div()
                .id(id)
                .py(px(6.0))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .cursor_pointer()
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(theme.text_primary))
                                .child(title.to_string()),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(rgb(theme.text_muted))
                                .child(desc.to_string()),
                        ),
                )
                .child(checkbox_box(checked, theme))
        };

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            // 顶部状态卡片
            .child(
                div()
                    .px(px(14.0))
                    .py(px(12.0))
                    .rounded(px(8.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .w(px(8.0))
                                            .h(px(8.0))
                                            .rounded_full()
                                            .bg(rgb(if running {
                                                theme.success
                                            } else {
                                                theme.text_muted
                                            })),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(theme.text_primary))
                                            .child(if running {
                                                "MCP 服务运行中"
                                            } else {
                                                "MCP 服务未运行"
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_muted))
                                    .child(status_addr),
                            ),
                    )
                    .child({
                        let mcp_refreshing = self.refreshing_tags.contains("mcp");
                        let color = if mcp_refreshing {
                            theme.accent
                        } else {
                            theme.text_primary
                        };
                        div()
                            .id("mcp-status-refresh")
                            .px(px(10.0))
                            .py(px(5.0))
                            .rounded(px(6.0))
                            .bg(rgb(if mcp_refreshing {
                                theme.bg_active
                            } else {
                                theme.bg_canvas
                            }))
                            .border_1()
                            .border_color(rgb(if mcp_refreshing {
                                theme.accent
                            } else {
                                theme.border
                            }))
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .text_xs()
                            .text_color(rgb(color))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _w, cx| {
                                    this.trigger_refresh_pulse("mcp", cx);
                                    this.restart_mcp_server(cx);
                                    this.push_toast(
                                        crate::toast::ToastLevel::Info,
                                        "MCP 状态已刷新",
                                        format!(
                                            "{}:{}",
                                            this.settings.mcp.host, this.settings.mcp.port
                                        ),
                                        cx,
                                    );
                                }),
                            )
                            .child(airtermis_ui_kit::refresh_icon(
                                "mcp-status-refresh-spin",
                                12.0,
                                color,
                                mcp_refreshing,
                            ))
                            .child(if mcp_refreshing { "刷新中…" } else { "刷新" })
                    }),
            )
            // 服务分区
            .child(div().text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("服务"))
            .child(
                mcp_chk_row(
                    "mcp-toggle-btn",
                    "启用本地 MCP 服务",
                    "启动 MCP 服务，让 Claude Code、Codex、Antigravity 无需知道 IP 或密码即可操作已保存的主机",
                    running,
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.toggle_mcp_server(cx);
                    }),
                ),
            )
            .child(
                mcp_chk_row(
                    "mcp-lan-toggle",
                    "允许 WSL / 局域网访问 (0.0.0.0)",
                    "改为监听 0.0.0.0（需携带访问令牌鉴权），便于 WSL2 或局域网内的 CLI 直接连接",
                    allow_lan,
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.settings.mcp.host = if this.settings.mcp.host == "0.0.0.0" {
                            "127.0.0.1".to_string()
                        } else {
                            "0.0.0.0".to_string()
                        };
                        this.restart_mcp_server(cx);
                    }),
                ),
            )
            // 端口行
            .child(
                div()
                    .py(px(4.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child("端口"),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_muted))
                                    .child("本地监听端口 (1024-65535)"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(div().w(px(96.0)).child(self.mcp_port_input.clone()))
                            .child(
                                div()
                                    .id("mcp-port-apply")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme.bg_canvas))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .text_xs()
                                    .text_color(rgb(theme.text_primary))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            let raw = this
                                                .mcp_port_input
                                                .read(cx)
                                                .value()
                                                .trim()
                                                .to_string();
                                            match raw.parse::<u16>() {
                                                Ok(p) if p >= 1024 => {
                                                    this.settings.mcp.port = p;
                                                    this.restart_mcp_server(cx);
                                                    this.push_toast(
                                                        crate::toast::ToastLevel::Success,
                                                        "MCP 端口已更新",
                                                        format!("当前监听端口: {p}"),
                                                        cx,
                                                    );
                                                }
                                                _ => {
                                                    this.push_toast(
                                                        crate::toast::ToastLevel::Warning,
                                                        "无效端口",
                                                        "请输入 1024 - 65535 之间的有效端口号",
                                                        cx,
                                                    );
                                                }
                                            }
                                        }),
                                    )
                                    .child("应用"),
                            ),
                    ),
            )
            // 访问令牌行
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(theme.text_primary))
                            .child("访问令牌"),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child("每次 MCP 请求均需在 Authorization: Bearer 请求头中携带"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .flex_1()
                                    .h(px(30.0))
                                    .px(px(10.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme.bg_canvas))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .flex()
                                    .items_center()
                                    .overflow_hidden()
                                    .text_xs()
                                    .text_color(rgb(theme.text_primary))
                                    .child(tok_disp),
                            )
                            .child(
                                div()
                                    .id("mcp-token-eye")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme.bg_canvas))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .text_xs()
                                    .text_color(rgb(theme.text_primary))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            this.mcp_token_visible = !this.mcp_token_visible;
                                            cx.notify();
                                        }),
                                    )
                                    .child(if self.mcp_token_visible { "隐藏" } else { "显示" }),
                            )
                            .child(
                                div()
                                    .id("mcp-token-copy")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme.bg_canvas))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .text_xs()
                                    .text_color(rgb(theme.text_primary))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _w, cx| {
                                            if let Ok(mut cb) = arboard::Clipboard::new() {
                                                let _ = cb.set_text(tok_for_copy.clone());
                                                this.push_toast(
                                                    crate::toast::ToastLevel::Success,
                                                    "已复制访问令牌",
                                                    "已复制到剪贴板",
                                                    cx,
                                                );
                                            }
                                        }),
                                    )
                                    .child("复制"),
                            )
                            .child(
                                div()
                                    .id("mcp-token-reset")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme.bg_canvas))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .text_xs()
                                    .text_color(rgb(theme.text_primary))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            this.reset_mcp_token(cx);
                                        }),
                                    )
                                    .child("重置令牌"),
                            ),
                    ),
            )
            // 权限分区
            .child(div().h(px(1.0)).bg(rgb(theme.border)))
            .child(div().text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("权限"))
            .child(
                mcp_chk_row(
                    "mcp-remote-exec",
                    "允许执行远程命令",
                    "启用 exec_command 工具",
                    self.settings.mcp.allow_remote_exec,
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _w, cx| {
                        this.settings.mcp.allow_remote_exec = !this.settings.mcp.allow_remote_exec;
                        this.restart_mcp_server(cx);
                    }),
                ),
            )
            .child(
                mcp_chk_row(
                    "mcp-local",
                    "允许本地终端执行命令",
                    "启用 list_local_shells 与 exec_local_command 工具",
                    self.settings.mcp.allow_local_exec,
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _w, cx| {
                        this.settings.mcp.allow_local_exec = !this.settings.mcp.allow_local_exec;
                        this.restart_mcp_server(cx);
                    }),
                ),
            )
            .child(
                mcp_chk_row(
                    "mcp-read",
                    "允许远程浏览、读取与下载文件",
                    "启用 list_files、read_remote_file 与 download_file 工具",
                    self.settings.mcp.allow_file_read,
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _w, cx| {
                        this.settings.mcp.allow_file_read = !this.settings.mcp.allow_file_read;
                        this.restart_mcp_server(cx);
                    }),
                ),
            )
            .child(
                mcp_chk_row(
                    "mcp-write",
                    "允许远程写入与上传文件",
                    "启用 write_remote_file 与 upload_file 工具",
                    self.settings.mcp.allow_file_write,
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _w, cx| {
                        this.settings.mcp.allow_file_write = !this.settings.mcp.allow_file_write;
                        this.restart_mcp_server(cx);
                    }),
                ),
            )
            // 指令拒绝规则分区
            .child(div().h(px(1.0)).bg(rgb(theme.border)))
            .child({
                let active_rules: Vec<String> = self
                    .settings
                    .mcp
                    .denied_commands
                    .iter()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty() && !s.starts_with('#'))
                    .collect();
                let active_count = active_rules.len();

                let mut chips_wrap = div().flex().flex_wrap().gap(px(6.0));
                if active_rules.is_empty() {
                    chips_wrap = chips_wrap.child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child("暂无拒绝规则，可输入关键字点击「添加」，或点击「填入推荐」一键启用高危/防泄露拦截"),
                    );
                } else {
                    for (idx, rule) in active_rules.iter().enumerate() {
                        let rule_for_del = rule.clone();
                        chips_wrap = chips_wrap.child(
                            div()
                                .id(("mcp-deny-chip", idx))
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(5.0))
                                .bg(rgb(theme.bg_surface))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .text_color(rgb(theme.text_primary))
                                        .child(rule.clone()),
                                )
                                .child(
                                    div()
                                        .id(("mcp-deny-del", idx))
                                        .px(px(2.0))
                                        .rounded(px(3.0))
                                        .text_size(px(11.0))
                                        .text_color(rgb(theme.text_muted))
                                        .cursor_pointer()
                                        .hover(move |s| {
                                            s.text_color(rgb(theme.danger))
                                                .bg(rgb(theme.bg_hover))
                                        })
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _ev, _w, cx| {
                                                let target = rule_for_del.to_lowercase();
                                                this.settings.mcp.denied_commands.retain(|r| {
                                                    r.trim().to_lowercase() != target
                                                });
                                                this.restart_mcp_server(cx);
                                            }),
                                        )
                                        .child("×"),
                                ),
                        );
                    }
                }

                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child(format!("指令拒绝规则（当前 {active_count} 条）")),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_muted))
                                    .child("不区分大小写子串匹配；MCP 执行远程或本地命令命中任意规则时立即拒绝并写入审计日志"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(self.mcp_denied_commands_input.clone()),
                            )
                            .child(
                                div()
                                    .id("mcp-deny-add")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme.accent))
                                    .text_xs()
                                    .text_color(rgb(0xffffff))
                                    .flex_shrink_0()
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            let raw = this
                                                .mcp_denied_commands_input
                                                .read(cx)
                                                .value()
                                                .to_string();
                                            let mut added = 0usize;
                                            for part in raw.split([',', '，', ';', '\n']) {
                                                let item = part.trim();
                                                if item.is_empty() || item.starts_with('#') {
                                                    continue;
                                                }
                                                let exists = this
                                                    .settings
                                                    .mcp
                                                    .denied_commands
                                                    .iter()
                                                    .any(|r| r.trim().eq_ignore_ascii_case(item));
                                                if !exists {
                                                    this.settings
                                                        .mcp
                                                        .denied_commands
                                                        .push(item.to_string());
                                                    added += 1;
                                                }
                                            }
                                            if added > 0 {
                                                this.mcp_denied_commands_input.update(
                                                    cx,
                                                    |inp, cx| inp.set_value(String::new(), cx),
                                                );
                                                this.restart_mcp_server(cx);
                                                this.push_toast(
                                                    crate::toast::ToastLevel::Success,
                                                    "已添加拒绝规则",
                                                    format!("新增 {added} 条规则并立即生效"),
                                                    cx,
                                                );
                                            }
                                        }),
                                    )
                                    .child("添加"),
                            )
                            .child(
                                div()
                                    .id("mcp-deny-preset")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme.bg_canvas))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .text_xs()
                                    .text_color(rgb(theme.text_primary))
                                    .flex_shrink_0()
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            let preset = airtermis_core::default_mcp_denied_commands();
                                            let mut added = 0usize;
                                            for item in preset {
                                                let exists = this
                                                    .settings
                                                    .mcp
                                                    .denied_commands
                                                    .iter()
                                                    .any(|r| r.trim().eq_ignore_ascii_case(&item));
                                                if !exists {
                                                    this.settings.mcp.denied_commands.push(item);
                                                    added += 1;
                                                }
                                            }
                                            this.restart_mcp_server(cx);
                                            this.push_toast(
                                                crate::toast::ToastLevel::Success,
                                                "已填入推荐拦截规则",
                                                format!(
                                                    "新增 {added} 条，当前共 {} 条",
                                                    this.settings.mcp.denied_commands.len()
                                                ),
                                                cx,
                                            );
                                        }),
                                    )
                                    .child("填入推荐"),
                            )
                            .child(
                                div()
                                    .id("mcp-deny-clear")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme.bg_canvas))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .text_xs()
                                    .text_color(rgb(theme.text_muted))
                                    .flex_shrink_0()
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            this.settings.mcp.denied_commands.clear();
                                            this.restart_mcp_server(cx);
                                            this.push_toast(
                                                crate::toast::ToastLevel::Info,
                                                "已清空 MCP 拒绝规则",
                                                "当前无指令拦截规则",
                                                cx,
                                            );
                                        }),
                                    )
                                    .child("清空"),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .p(px(10.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .child(chips_wrap),
                    )
            })
            .child(
                div()
                    .pt(px(4.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id("mcp-copy-cfg")
                            .px(px(10.0))
                            .py(px(5.0))
                            .rounded(px(5.0))
                            .bg(rgb(theme.accent))
                            .text_xs()
                            .text_color(rgb(0xffffff))
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _window, cx| {
                                    if let Ok(mut cb) = arboard::Clipboard::new() {
                                        let _ = cb.set_text(snippet_for_copy.clone());
                                        this.push_toast(
                                            crate::toast::ToastLevel::Success,
                                            "已复制 MCP 配置",
                                            "JSON 配置已复制到剪贴板",
                                            cx,
                                        );
                                    }
                                }),
                            )
                            .child(icon(ICON_COPY, 12.0, 0xffffff))
                            .child(t(locale, "Copy Config")),
                    ),
            )
    }
}
