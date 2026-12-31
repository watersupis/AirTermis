//! 设置弹窗主框架与常规、安全、终端、SSH 密钥、主机导入、备份、更新、关于等分页。

use super::*;

impl AirTermisWorkspace {
    pub(super) fn render_settings_modal(
        &self,
        section: SettingsSection,
        theme: &AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let right_pane = match section {
            SettingsSection::General => self.render_settings_general(theme, locale, cx),
            SettingsSection::Security => self.render_settings_security(theme, cx),
            SettingsSection::Terminal => self.render_settings_terminal(theme, cx),
            SettingsSection::Appearance => self.render_settings_appearance(theme, cx),
            SettingsSection::SshKeys => self.render_settings_ssh_keys(theme, cx),
            SettingsSection::HostImport => self.render_settings_host_import(theme, cx),
            SettingsSection::Sftp => self.render_settings_sftp(theme, cx),
            SettingsSection::Mcp => self.render_settings_mcp(theme, locale, cx),
            SettingsSection::Backup => self.render_settings_backup(theme, cx),
            SettingsSection::About => self.render_settings_about(theme, cx),
        };

        let nav_item = |id: &'static str,
                        label: &'static str,
                        target: SettingsSection,
                        icon_path: &'static str| {
            let active = section == target;
            div()
                .id(id)
                .px(px(10.0))
                .py(px(7.0))
                .rounded(px(6.0))
                .border_l_2()
                .border_color(if active {
                    rgb(theme.accent)
                } else {
                    rgb(theme.bg_canvas)
                })
                .flex()
                .items_center()
                .gap(px(9.0))
                .cursor_pointer()
                .bg(if active {
                    rgb(theme.bg_active)
                } else {
                    rgb(theme.bg_canvas)
                })
                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, _window, cx| {
                        this.modal = ActiveModal::Settings(target);
                        if target == SettingsSection::SshKeys {
                            this.refresh_ssh_keys_cache(cx);
                        }
                        cx.notify();
                    }),
                )
                .child(icon(
                    icon_path,
                    14.0,
                    if active { theme.accent } else { theme.text_muted },
                ))
                .child(
                    div()
                        .text_xs()
                        .font_weight(if active {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if active {
                            rgb(theme.accent)
                        } else {
                            rgb(theme.text_primary)
                        })
                        .child(t(locale, label)),
                )
        };

        div()
            .w(px(740.0))
            .h(px(540.0))
            .rounded(px(12.0))
            .bg(rgb(theme.bg_canvas))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .h(px(46.0))
                    .px(px(20.0))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text_primary))
                            .child("Settings"),
                    )
                    .child(
                        div()
                            .id("close-settings")
                            .p(px(4.0))
                            .rounded(px(4.0))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )
                            .child(icon(ICON_CLOSE, 14.0, theme.text_muted)),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_row()
                    .child({
                        let nav_scroll = self.scroll_handle("modal:settings-nav");
                        div()
                            .relative()
                            .w(px(176.0))
                            .flex_shrink_0()
                            .border_r_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .id("settings-nav-scroll")
                                    .flex_1()
                                    .min_h_0()
                                    .p(px(12.0))
                                    .flex()
                                    .flex_col()
                                    .gap(px(3.0))
                                    .overflow_y_scroll()
                                    .track_scroll(&nav_scroll)
                            .child(nav_item("set-gen", "General", SettingsSection::General, ICON_SETTINGS))
                            .child(nav_item("set-sec", "Security", SettingsSection::Security, ICON_LOGS))
                            .child(nav_item("set-term", "Terminal", SettingsSection::Terminal, ICON_TERMINAL))
                            .child(nav_item("set-app", "Appearance", SettingsSection::Appearance, ICON_PALETTE))
                            .child(nav_item("set-keys", "SSH Keys", SettingsSection::SshKeys, ICON_SERVER))
                            .child(nav_item("set-imp", "Host Import", SettingsSection::HostImport, ICON_DOWNLOAD))
                            .children(
                                self.slot_contributions(PluginSlot::SettingsTab)
                                    .into_iter()
                                    .enumerate()
                                    .map(|(idx, (plg, contrib))| {
                                        let icon_path =
                                            AirTermisWorkspace::plugin_icon_asset(contrib.icon.as_deref());
                                        let label = contrib.label.clone();
                                        let mapped_sec = match contrib.id.as_str() {
                                            "settings.sftp" => Some(SettingsSection::Sftp),
                                            "settings.mcp" => Some(SettingsSection::Mcp),
                                            _ => None,
                                        };
                                        if let Some(sec) = mapped_sec {
                                            let active = section == sec;
                                            div()
                                                .id(("set-plg-tab", idx))
                                                .px(px(10.0))
                                                .py(px(7.0))
                                                .rounded(px(6.0))
                                                .border_l_2()
                                                .border_color(if active {
                                                    rgb(theme.accent)
                                                } else {
                                                    rgb(theme.bg_canvas)
                                                })
                                                .flex()
                                                .items_center()
                                                .gap(px(9.0))
                                                .cursor_pointer()
                                                .bg(if active {
                                                    rgb(theme.bg_active)
                                                } else {
                                                    rgb(theme.bg_canvas)
                                                })
                                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(move |this, _ev, _window, cx| {
                                                        this.modal = ActiveModal::Settings(sec);
                                                        cx.notify();
                                                    }),
                                                )
                                                .child(icon(
                                                    icon_path,
                                                    14.0,
                                                    if active {
                                                        theme.accent
                                                    } else {
                                                        theme.text_muted
                                                    },
                                                ))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(if active {
                                                            FontWeight::SEMIBOLD
                                                        } else {
                                                            FontWeight::NORMAL
                                                        })
                                                        .text_color(rgb(if active {
                                                            theme.accent
                                                        } else {
                                                            theme.text_secondary
                                                        }))
                                                        .child(label),
                                                )
                                        } else {
                                            let pid = plg.id.clone();
                                            let cid = contrib.id.clone();
                                            div()
                                                .id(("set-plg-tab", idx))
                                                .px(px(10.0))
                                                .py(px(7.0))
                                                .rounded(px(6.0))
                                                .border_l_2()
                                                .border_color(rgb(theme.bg_canvas))
                                                .flex()
                                                .items_center()
                                                .gap(px(9.0))
                                                .cursor_pointer()
                                                .bg(rgb(theme.bg_canvas))
                                                .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(move |this, _ev, _window, cx| {
                                                        this.invoke_plugin_contribution(
                                                            &pid, &cid, None, cx,
                                                        );
                                                    }),
                                                )
                                                .child(icon(icon_path, 14.0, theme.text_muted))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(rgb(theme.text_secondary))
                                                        .child(label),
                                                )
                                        }
                                    }),
                            )
                            .child(nav_item("set-bak", "Backup", SettingsSection::Backup, ICON_LOGS))
                            .child(nav_item("set-about", "About", SettingsSection::About, ICON_INFO)),
                            )
                            .children(render_v_scrollbar(&nav_scroll, theme))
                    })
                    .child(wrap_v_scroll(
                        div()
                            .id("settings-body-scroll")
                            .min_w_0()
                            .w_full()
                            .flex_1()
                            .min_h_0()
                            .p(px(20.0))
                            .overflow_y_scroll()
                            .child(right_pane),
                        &self.scroll_handle("modal:settings-body"),
                        true,
                        theme,
                    )),
            )
    }

    pub(super) fn render_settings_general(
        &self,
        theme: &AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(setting_row(
                "语言",
                "选择 AirTermis 的界面语言",
                theme,
                self.render_select_dropdown(
                    "set-lang-toggle",
                    locale,
                    vec![(Locale::En, "English"), (Locale::ZhCn, "简体中文")],
                    theme,
                    cx,
                    |this, val, cx| {
                        this.settings.locale = val;
                        this.persist_settings();
                        cx.notify();
                    },
                ),
            ))
            .child(
                div()
                    .pt(px(8.0))
                    .text_size(px(11.0))
                    .text_color(rgb(theme.text_muted))
                    .child("会话"),
            )
            .child(setting_row(
                "会话恢复提示",
                "启动时显示恢复上次会话提示",
                theme,
                toggle_switch("sw-rec", self.settings.session_recovery_prompt, theme).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.settings.session_recovery_prompt = !this.settings.session_recovery_prompt;
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            ))
            .child(setting_row(
                "在标签标题中显示运行程序",
                "根据终端 OSC 标题在标签页上动态附加当前前台程序/目录摘要",
                theme,
                toggle_switch("sw-prog", self.settings.show_running_program_in_tab, theme)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _window, cx| {
                            this.settings.show_running_program_in_tab =
                                !this.settings.show_running_program_in_tab;
                            this.persist_settings();
                            cx.notify();
                        }),
                    ),
            ))
    }

    pub(super) fn render_settings_security(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
        let vault_exists = config_dir().join(".vault.key").is_file();
        let known_hosts_path = config_dir().join("known_hosts.json");
        let trusted_count = std::fs::read_to_string(&known_hosts_path)
            .ok()
            .and_then(|raw| {
                serde_json::from_str::<std::collections::HashMap<String, String>>(&raw).ok()
            })
            .map(|m| m.len())
            .unwrap_or(0);
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(rgb(theme.text_muted))
                    .child("本地加密与主机公钥校验"),
            )
            .child(
                div()
                    .p(px(12.0))
                    .rounded(px(8.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text_primary))
                            .child(if vault_exists {
                                "本地凭据加密存储已启用（SHA-256-CTR + MAC 校验）"
                            } else {
                                "本地凭据加密存储就绪（首次保存密码/私钥口令时自动生成本地密钥）"
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child(format!(
                                "SSH 密码与私钥口令在 SQLite 中以 enc:v1 密文形式存储 · 数据库: {}",
                                db_path().display()
                            )),
                    ),
            )
            .child(setting_row(
                "SSH 服务端公钥首次信任校验 (TOFU)",
                &format!(
                    "已记录 {} 台主机的 SHA-256 公钥指纹；若服务端公钥异常变更将自动阻断连接防中间人攻击",
                    trusted_count
                ),
                theme,
                div()
                    .id("sec-clear-known-hosts")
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
                            for h in &this.ssh_hosts {
                                airtermis_ssh::forget_known_host(h);
                            }
                            let _ = std::fs::remove_file(config_dir().join("known_hosts.json"));
                            this.push_toast(
                                crate::toast::ToastLevel::Info,
                                "已重置主机公钥指纹",
                                "下次连接各 SSH 主机时将重新记录并信任其最新公钥",
                                cx,
                            );
                            cx.notify();
                        }),
                    )
                    .child("重置已信任指纹"),
            ))
    }

    pub(super) fn render_settings_terminal(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
        let fs = self.settings.font_size;
        let lh = self.settings.line_height;
        let sb = self.settings.scrollback_lines;
        let idle = self.settings.idle_disconnect_minutes;
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(div().text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("会话录制与超时"))
            .child(setting_row(
                "自动录制会话",
                "每次终端连接时自动开始可回放录制",
                theme,
                toggle_switch("sw-autorec", self.settings.auto_record_sessions, theme)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _window, cx| {
                            this.settings.auto_record_sessions = !this.settings.auto_record_sessions;
                            this.persist_settings();
                            cx.notify();
                        }),
                    ),
            ))
            .child(setting_row(
                "空闲自动断线",
                "终端长时间无输入输出后自动断开连接",
                theme,
                self.render_select_dropdown(
                    "cycle-idle-btn",
                    idle,
                    vec![
                        (0u32, "不限制"),
                        (15, "15 分钟"),
                        (30, "30 分钟"),
                        (60, "60 分钟"),
                        (120, "120 分钟"),
                    ],
                    theme,
                    cx,
                    |this, val, cx| {
                        this.settings.idle_disconnect_minutes = val;
                        this.persist_settings();
                        cx.notify();
                    },
                ),
            ))
            .child(div().pt(px(6.0)).text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("字体"))
            .child(setting_row(
                "字号",
                "调整终端字符渲染大小（10 - 24 px）",
                theme,
                stepper_box(
                    "font-dec",
                    "font-inc",
                    format!("{fs:.0} px"),
                    theme,
                    cx.listener(|this, _ev, _window, cx| {
                        let sz = (this.settings.font_size - 1.0).max(10.0);
                        this.settings.font_size = sz;
                        for tab in &this.tabs {
                            if let crate::workspace::TabBody::Terminal { view, .. } = &tab.body {
                                view.update(cx, |v, cx| v.set_font_size(sz, cx));
                            }
                        }
                        this.persist_settings();
                        cx.notify();
                    }),
                    cx.listener(|this, _ev, _window, cx| {
                        let sz = (this.settings.font_size + 1.0).min(24.0);
                        this.settings.font_size = sz;
                        for tab in &this.tabs {
                            if let crate::workspace::TabBody::Terminal { view, .. } = &tab.body {
                                view.update(cx, |v, cx| v.set_font_size(sz, cx));
                            }
                        }
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            ))
            .child(setting_row(
                "行高",
                "终端行间距倍数（1.00 - 1.80）",
                theme,
                stepper_box(
                    "lh-dec",
                    "lh-inc",
                    format!("{lh:.2}"),
                    theme,
                    cx.listener(|this, _ev, _window, cx| {
                        let next =
                            (((this.settings.line_height - 0.05) * 20.0).round() / 20.0)
                                .clamp(1.00, 1.80);
                        this.settings.line_height = next;
                        for tab in &this.tabs {
                            if let crate::workspace::TabBody::Terminal { view, .. } = &tab.body {
                                view.update(cx, |v, cx| v.set_line_height(next, cx));
                            }
                        }
                        this.persist_settings();
                        cx.notify();
                    }),
                    cx.listener(|this, _ev, _window, cx| {
                        let next =
                            (((this.settings.line_height + 0.05) * 20.0).round() / 20.0)
                                .clamp(1.00, 1.80);
                        this.settings.line_height = next;
                        for tab in &this.tabs {
                            if let crate::workspace::TabBody::Terminal { view, .. } = &tab.body {
                                view.update(cx, |v, cx| v.set_line_height(next, cx));
                            }
                        }
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            ))
            .child(div().pt(px(6.0)).text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("行为"))
            .child(setting_row(
                "光标闪烁",
                "在终端中启用光标闪烁动画",
                theme,
                toggle_switch("sw-blink", self.settings.cursor_blink, theme).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.settings.cursor_blink = !this.settings.cursor_blink;
                        let enabled = this.settings.cursor_blink;
                        for tab in &this.tabs {
                            if let crate::workspace::TabBody::Terminal { view, .. } = &tab.body {
                                view.update(cx, |view, cx| view.set_cursor_blink(enabled, cx));
                            }
                        }
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            ))
            .child(setting_row(
                "自动提示符与日志高亮",
                "为未着色的 Shell 提示符及 ERROR/WARN/OK 等关键词按当前终端主题自动上色（不影响 vim/htop）",
                theme,
                toggle_switch(
                    "sw-auto-hl",
                    self.settings.terminal_auto_highlight,
                    theme,
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.settings.terminal_auto_highlight =
                            !this.settings.terminal_auto_highlight;
                        let enabled = this.settings.terminal_auto_highlight;
                        for tab in &this.tabs {
                            if let crate::workspace::TabBody::Terminal { view, .. } = &tab.body {
                                view.update(cx, |view, cx| view.set_auto_highlight(enabled, cx));
                            }
                        }
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            ))
            .child(setting_row(
                "回看缓冲行数",
                "保留在终端滚动历史中的最大行数",
                theme,
                self.render_select_dropdown(
                    "cycle-sb-btn",
                    sb,
                    vec![
                        (5_000usize, "5000 行"),
                        (10_000, "10000 行"),
                        (20_000, "20000 行"),
                        (50_000, "50000 行"),
                    ],
                    theme,
                    cx,
                    |this, val, cx| {
                        this.settings.scrollback_lines = val;
                        this.persist_settings();
                        cx.notify();
                    },
                ),
            ))
            .child(setting_row(
                "选中即复制",
                "鼠标拖动选中文本后自动写入系统剪贴板",
                theme,
                toggle_switch("sw-copysel", self.settings.copy_on_select, theme).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        let enabled = !this.settings.copy_on_select;
                        this.settings.copy_on_select = enabled;
                        for tab in &this.tabs {
                            if let crate::workspace::TabBody::Terminal { view, .. } = &tab.body {
                                view.update(cx, |v, cx| v.set_copy_on_select(enabled, cx));
                            }
                        }
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            ))
    }

    pub(super) fn render_settings_ssh_keys(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
        let ssh_dir = dirs::home_dir()
            .unwrap_or_else(|| std::path::PathBuf::from("."))
            .join(".ssh");
        let keys = &self.ssh_keys_cache;

        let mut list = div().flex().flex_col().gap(px(6.0));
        if self.ssh_keys_loading && keys.is_empty() {
            list = list.child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("正在读取 SSH 密钥与指纹..."),
            );
        } else if keys.is_empty() {
            list = list.child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child(format!("未在 {} 中检测到私钥文件", ssh_dir.display())),
            );
        } else {
            for (idx, item) in keys.iter().enumerate() {
                let name = item.name.clone();
                let full_path = item.full_path.clone();
                let has_public = item.has_public;
                let fingerprint = item.fingerprint.clone();
                let copy_p = full_path.clone();
                let public_copy_path = format!("{full_path}.pub");
                let private_key_path = full_path.clone();
                list = list.child(
                    div()
                        .id(("ssh-key-row", idx))
                        .px(px(12.0))
                        .py(px(8.0))
                        .rounded(px(6.0))
                        .bg(rgb(theme.bg_surface))
                        .border_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).child(name))
                                        .child(
                                            div()
                                                .px(px(5.0))
                                                .py(px(1.0))
                                                .rounded(px(4.0))
                                                .bg(rgb(theme.bg_active))
                                                .text_size(px(9.0))
                                                .text_color(rgb(theme.accent))
                                                .child("SSH"),
                                        )
                                        .child(
                                            div()
                                                .px(px(5.0))
                                                .py(px(1.0))
                                                .rounded(px(4.0))
                                                .bg(rgb(theme.bg_canvas))
                                                .text_size(px(9.0))
                                                .text_color(rgb(theme.text_muted))
                                                .child(if has_public { ".pub" } else { "无公钥" }),
                                        ),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .whitespace_nowrap()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .text_size(px(11.0))
                                        .text_color(rgb(theme.text_muted))
                                        .child(fingerprint),
                                ),
                        )
                        .child(
                            div()
                                .id(("copy-key", idx))
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(4.0))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .text_xs()
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _window, cx| {
                                        if let Ok(mut cb) = arboard::Clipboard::new() {
                                            let _ = cb.set_text(copy_p.clone());
                                            this.status_message = "已复制私钥路径".into();
                                            cx.notify();
                                        }
                                    }),
                                )
                                .child(icon(ICON_COPY, 11.5, theme.text_secondary))
                                .child("复制路径"),
                        )
                        .children(has_public.then(|| {
                            div()
                                .id(("copy-public-key", idx))
                                .ml(px(6.0))
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(4.0))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .text_xs()
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .cursor_pointer()
                                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _ev, _window, cx| {
                                    let public_key = std::fs::read_to_string(&public_copy_path)
                                        .unwrap_or_else(|_| "无法读取公钥文件".into());
                                    if let Ok(mut clipboard) = arboard::Clipboard::new() {
                                        let _ = clipboard.set_text(public_key);
                                        this.status_message = format!("已复制 {} 的公钥", std::path::Path::new(&private_key_path).file_name().and_then(|name| name.to_str()).unwrap_or("SSH 密钥")).into();
                                        cx.notify();
                                    }
                                }))
                                .child(icon(ICON_COPY, 11.5, theme.text_secondary))
                                .child("复制公钥")
                        })),
                );
            }
        }
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                            .child(format!("管理 {} 中的 OpenSSH 私钥；指纹由 ssh-keygen 读取", ssh_dir.display())),
                    )
                    .child(
                        div()
                            .id("ssh-key-import-ppk")
                            .px(px(9.0))
                            .py(px(5.0))
                            .rounded(px(5.0))
                            .bg(rgb(theme.bg_active))
                            .text_xs()
                            .text_color(rgb(theme.warning))
                            .cursor_pointer()
                                    .on_mouse_down(MouseButton::Left, cx.listener(|_this, _ev, _window, cx| {
                                let rx = cx.prompt_for_paths(PathPromptOptions {
                                    files: true,
                                    directories: false,
                                    multiple: false,
                                    prompt: Some("选择 PuTTY .ppk 私钥文件（需要安装 puttygen）".into()),
                                });
                                cx.spawn(async move |this, cx| {
                                    let path = match rx.await {
                                        Ok(Ok(Some(mut paths))) => paths.pop(),
                                        _ => None,
                                    };
                                    let Some(path) = path else { return; };
                                    let result = (|| -> std::io::Result<std::path::PathBuf> {
                                        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("imported-key");
                                        let dest_dir = dirs::home_dir().unwrap_or_default().join(".ssh");
                                        std::fs::create_dir_all(&dest_dir)?;
                                        let mut dest = dest_dir.join(stem);
                                        if dest.exists() {
                                            dest = dest_dir.join(format!("{stem}-imported-{}", std::process::id()));
                                        }
                                        let mut pcmd = std::process::Command::new("puttygen");
                                        pcmd.arg(&path)
                                            .args(["-O", "private-openssh", "-o"])
                                            .arg(&dest);
                                        #[cfg(windows)]
                                        {
                                            use std::os::windows::process::CommandExt;
                                            pcmd.creation_flags(0x0800_0000);
                                        }
                                        let output = pcmd.output()?;
                                        if !output.status.success() {
                                            return Err(std::io::Error::other(String::from_utf8_lossy(&output.stderr).trim().to_string()));
                                        }
                                        Ok(dest)
                                    })();
                                    let _ = this.update(cx, |this, cx| {
                                        match result {
                                            Ok(dest) => this.push_toast(crate::toast::ToastLevel::Success, "已导入 SSH 密钥", format!("已转换为 OpenSSH 私钥：{}", dest.display()), cx),
                                            Err(err) => this.push_toast(crate::toast::ToastLevel::Error, "导入 PPK 失败", format!("请确认 puttygen 已加入 PATH。{err}"), cx),
                                        }
                                        cx.notify();
                                    });
                                }).detach();
                            }))
                            .child("导入 PPK"),
                    )
                    .child(
                        div()
                            .id("ssh-key-generate-ed25519")
                            .px(px(9.0))
                            .py(px(5.0))
                            .rounded(px(5.0))
                            .bg(rgb(theme.accent))
                            .text_xs()
                            .text_color(rgb(0xffffff))
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _ev, _window, cx| {
                                let result = (|| -> std::io::Result<std::path::PathBuf> {
                                    let dir = dirs::home_dir().unwrap_or_default().join(".ssh");
                                    std::fs::create_dir_all(&dir)?;
                                    let base = dir.join("id_ed25519_hypershell");
                                    let path = if base.exists() {
                                        dir.join(format!("id_ed25519_hypershell-{}", chrono::Local::now().format("%Y%m%d-%H%M%S")))
                                    } else { base };
                                    let mut cmd = std::process::Command::new("ssh-keygen");
                                    cmd.args(["-q", "-t", "ed25519", "-N", ""])
                                        .arg("-C")
                                        .arg("AirTermis")
                                        .arg("-f")
                                        .arg(&path);
                                    #[cfg(windows)]
                                    {
                                        use std::os::windows::process::CommandExt;
                                        cmd.creation_flags(0x0800_0000);
                                    }
                                    let output = cmd.output()?;
                                    if !output.status.success() {
                                        return Err(std::io::Error::other(String::from_utf8_lossy(&output.stderr).trim().to_string()));
                                    }
                                    Ok(path)
                                })();
                                match result {
                                    Ok(path) => {
                                        this.push_toast(crate::toast::ToastLevel::Success, "SSH 密钥已生成", format!("{}（未设置口令）", path.display()), cx);
                                        this.refresh_ssh_keys_cache(cx);
                                    }
                                    Err(err) => this.push_toast(crate::toast::ToastLevel::Error, "生成 SSH 密钥失败", format!("请确认 OpenSSH ssh-keygen 已安装。{err}"), cx),
                                }
                                cx.notify();
                            }))
                            .child("生成密钥"),
                    ),
            )
            .child(list)
    }

    pub(super) fn render_settings_host_import(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
        let import_action = |id: &'static str,
                             title: &'static str,
                             description: &'static str,
                             label: &'static str,
                             icon_path: &'static str,
                             action: Box<dyn Fn(&mut AirTermisWorkspace, &mut Window, &mut Context<AirTermisWorkspace>) + 'static>,
                             _this: &AirTermisWorkspace,
                             cx: &mut Context<AirTermisWorkspace>| {
            let action = std::rc::Rc::new(action);
            div()
                .id(id)
                .py(px(10.0))
                .border_b_1()
                .border_color(rgb(theme.border))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(3.0))
                        .child(div().text_xs().text_color(rgb(theme.text_primary)).child(title))
                        .child(div().text_size(px(11.0)).text_color(rgb(theme.text_muted)).child(description)),
                )
                .child(
                    div()
                        .px(px(10.0))
                        .py(px(5.0))
                        .rounded(px(5.0))
                        .bg(rgb(theme.bg_surface))
                        .border_1()
                        .border_color(rgb(theme.border))
                        .text_xs()
                        .text_color(rgb(theme.text_primary))
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .cursor_pointer()
                        .hover(move |style| style.bg(rgb(theme.bg_hover)))
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _ev, window, cx| {
                            action(this, window, cx);
                        }))
                        .child(icon(icon_path, 12.0, theme.text_secondary))
                        .child(label),
                )
        };

        let ssh_config_action: Box<dyn Fn(&mut AirTermisWorkspace, &mut Window, &mut Context<AirTermisWorkspace>) + 'static> = Box::new(|this, _window, cx| {
            this.import_ssh_hosts_from_dialog(cx);
        });
        let putty_action: Box<dyn Fn(&mut AirTermisWorkspace, &mut Window, &mut Context<AirTermisWorkspace>) + 'static> = Box::new(|this, _window, cx| {
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                let output = std::process::Command::new("reg")
                    .args(["query", "HKCU\\Software\\SimonTatham\\PuTTY\\Sessions", "/s"])
                    .creation_flags(0x0800_0000)
                    .output();
                let parsed = output.ok().filter(|result| result.status.success()).map(|result| {
                    let text = String::from_utf8_lossy(&result.stdout);
                    let mut hosts = Vec::new();
                    let mut name = None;
                    let mut hostname = String::new();
                    let mut username = "root".to_string();
                    let mut port = 22u16;
                    let flush = |name: &mut Option<String>, hostname: &mut String, username: &mut String, port: &mut u16, hosts: &mut Vec<airtermis_core::SshHostEntry>| {
                        if let Some(name) = name.take() {
                            if !hostname.trim().is_empty() {
                                hosts.push(airtermis_core::SshHostEntry { id: uuid::Uuid::new_v4().to_string(), name: name.replace("%20", " "), hostname: std::mem::take(hostname), port: *port, username: std::mem::replace(username, "root".into()), group_name: "UNGROUPED".into(), color: String::new(), password: None, identity_file: None, passphrase: None });
                            }
                            *port = 22;
                        }
                    };
                    for line in text.lines() {
                        let line = line.trim();
                        if line.starts_with("HKEY_CURRENT_USER\\") {
                            flush(&mut name, &mut hostname, &mut username, &mut port, &mut hosts);
                            name = line.rsplit('\\').next().map(str::to_string);
                        } else {
                            let mut parts = line.split_whitespace();
                            let Some(key) = parts.next() else { continue; };
                            let _kind = parts.next();
                            let value = parts.collect::<Vec<_>>().join(" ");
                            match key.to_ascii_lowercase().as_str() {
                                "hostname" => hostname = value,
                                "username" => username = value,
                                "portnumber" => port = value.strip_prefix("0x").and_then(|v| u16::from_str_radix(v, 16).ok()).or_else(|| value.parse().ok()).unwrap_or(22),
                                _ => {}
                            }
                        }
                    }
                    flush(&mut name, &mut hostname, &mut username, &mut port, &mut hosts);
                    hosts
                }).unwrap_or_default();
                if parsed.is_empty() {
                    this.push_toast(crate::toast::ToastLevel::Warning, "未找到 PuTTY 会话", "请确认当前 Windows 用户的 PuTTY 会话注册表存在。", cx);
                } else {
                    let count = parsed.len();
                    for host in parsed { let _ = this.storage.upsert_host(&host); }
                    this.ssh_hosts = this.storage.list_hosts().unwrap_or_default();
                    this.probe_all_hosts_reachability(cx);
                    this.push_toast(crate::toast::ToastLevel::Success, "PuTTY 导入完成", format!("已导入 {count} 个会话"), cx);
                }
            }
            #[cfg(not(windows))]
            this.push_toast(crate::toast::ToastLevel::Warning, "当前平台不支持", "PuTTY 会话注册表导入仅适用于 Windows。", cx);
            cx.notify();
        });
        let sshmanager_action: Box<dyn Fn(&mut AirTermisWorkspace, &mut Window, &mut Context<AirTermisWorkspace>) + 'static> = Box::new(|_this, _window, cx| {
            let rx = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt: Some("选择 SshManager SQLite 数据库".into()) });
            cx.spawn(async move |this, cx| {
                let path = match rx.await { Ok(Ok(Some(mut paths))) => paths.pop(), _ => None };
                let Some(path) = path else { return; };
                let _ = this.update(cx, |this, cx| {
                    match this.storage.import_sshmanager_database(&path) {
                        Ok(count) if count > 0 => {
                            this.ssh_hosts = this.storage.list_hosts().unwrap_or_default();
                            this.probe_all_hosts_reachability(cx);
                            this.push_toast(crate::toast::ToastLevel::Success, "SshManager 导入完成", format!("已导入 {count} 台主机"), cx);
                        }
                        Ok(_) => this.push_toast(crate::toast::ToastLevel::Warning, "未找到主机数据", "数据库中没有可识别的主机表或地址字段。", cx),
                        Err(err) => this.push_toast(crate::toast::ToastLevel::Error, "SshManager 导入失败", format!("{err:#}"), cx),
                    }
                    cx.notify();
                });
            }).detach();
        });
        div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(rgb(theme.text_primary)).child("主机导入"))
            .child(import_action("import-ssh-config", "导入 SSH 配置", "读取 ~/.ssh/config 中的 Host、HostName、User、Port 与 IdentityFile。", "打开", ICON_FOLDER, ssh_config_action, self, cx))
            .child(import_action("import-putty", "从 PuTTY 导入", "从当前 Windows 用户的 PuTTY 会话注册表读取连接信息。", "导入", ICON_DOWNLOAD, putty_action, self, cx))
            .child(import_action("import-sshmanager", "从 SshManager 导入", "选择 SshManager SQLite 数据库并识别主机、分组与密钥字段。", "打开", ICON_FOLDER, sshmanager_action, self, cx))
    }

    pub(super) fn render_settings_backup(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
        let bak_dir = config_dir().join("backups");
        let bak_dir_btn = bak_dir.clone();
        let mut backups: Vec<(String, std::path::PathBuf, u64, Option<std::time::SystemTime>)> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&bak_dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()) == Some("db") {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    let modified = entry.metadata().ok().and_then(|metadata| metadata.modified().ok());
                    backups.push((name, p, size, modified));
                }
            }
        }
        backups.sort_by(|a, b| b.0.cmp(&a.0));

        let mut list = div().flex().flex_col().gap(px(6.0));
        if backups.is_empty() {
            list = list.child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("暂无历史备份文件。"),
            );
        } else {
            for (idx, (name, path, size, modified)) in backups.into_iter().take(15).enumerate() {
                let restore_path = path.clone();
                let restore_backup_dir = bak_dir.clone();
                let is_auto = name.starts_with("airtermis-auto-backup-");
                let modified_label = modified
                    .map(|time| chrono::DateTime::<chrono::Local>::from(time).format("%Y/%m/%d %H:%M:%S").to_string())
                    .unwrap_or_else(|| "时间未知".into());
                list = list.child(
                    div()
                        .id(("bak-row", idx))
                        .px(px(12.0))
                        .py(px(8.0))
                        .rounded(px(6.0))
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
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(theme.text_primary))
                                                .child(name),
                                        )
                                        .child(
                                            div()
                                                .px(px(5.0))
                                                .py(px(1.0))
                                                .rounded(px(4.0))
                                                .bg(rgb(if is_auto {
                                                    theme.bg_active
                                                } else {
                                                    theme.bg_canvas
                                                }))
                                                .text_size(px(10.0))
                                                .text_color(rgb(if is_auto {
                                                    theme.accent
                                                } else {
                                                    theme.text_muted
                                                }))
                                                .child(if is_auto { "自动" } else { "手动" }),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.0))
                                        .text_color(rgb(theme.text_muted))
                                        .child(format!(
                                            "{} · {:.1} MB{}",
                                            modified_label,
                                            size as f64 / (1024.0 * 1024.0),
                                            if idx == 0 { "  ·  最新" } else { "" }
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .id(("bak-restore", idx))
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(4.0))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .text_xs()
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _ev, _window, cx| {
                                        let pre_restore = restore_backup_dir.join(format!(
                                            "airtermis-before-restore-{}.db",
                                            chrono::Local::now().format("%Y%m%d-%H%M%S")
                                        ));
                                        let backup_result = this.storage.backup_to(&pre_restore);
                                        match backup_result.and_then(|_| this.storage.restore_from(&restore_path)) {
                                            Ok(_) => {
                                                this.ssh_hosts = this.storage.list_hosts().unwrap_or_default();
                                                this.probe_all_hosts_reachability(cx);
                                                this.status_message = format!(
                                                    "数据库已恢复；恢复前数据已保存到 {}",
                                                    pre_restore.display()
                                                ).into();
                                            }
                                            Err(e) => {
                                                this.status_message =
                                                    format!("恢复失败: {e}").into();
                                            }
                                        }
                                        cx.notify();
                                    }),
                                )
                                .child(icon(ICON_RESTORE, 11.5, theme.text_secondary))
                                .child("恢复"),
                        ),
                );
            }
        }

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(div().text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("数据库备份"))
            .child(setting_row(
                "创建备份",
                &format!("保存至 {}", bak_dir.display()),
                theme,
                div()
                    .id("btn-backup-now")
                    .px(px(12.0))
                    .py(px(6.0))
                    .rounded(px(6.0))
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
                            let dest = bak_dir_btn.join(format!(
                                "airtermis-backup-{}.db",
                                chrono::Local::now().format("%Y-%m-%dT%H-%M-%S")
                            ));
                            match this.storage.backup_to(&dest) {
                                Ok(_) => {
                                    this.status_message =
                                        format!("已备份至 {}", dest.display()).into();
                                }
                                Err(e) => {
                                    this.status_message = format!("备份失败: {e}").into();
                                }
                            }
                            cx.notify();
                        }),
                    )
                    .child(icon(ICON_DOWNLOAD, 12.0, 0xffffff))
                    .child("立即备份"),
            ))
            .child(div().h(px(1.0)).bg(rgb(theme.border)))
            .child(div().text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("自动备份"))
            .child(setting_row(
                "启用定时自动备份",
                "按设定间隔自动备份数据库，最多保留最近 5 份自动备份，超出自动清理最旧一份（不影响手动备份）",
                theme,
                div()
                    .id("bak-auto-toggle")
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _window, cx| {
                            this.settings.auto_backup_enabled = !this.settings.auto_backup_enabled;
                            this.persist_settings();
                            if this.settings.auto_backup_enabled {
                                let storage = this.storage.clone();
                                let hours = this.settings.auto_backup_interval_hours.max(1);
                                cx.spawn(async move |this, cx| {
                                    let _ = cx
                                        .background_executor()
                                        .spawn(async move {
                                            crate::workspace::run_auto_backup_if_due(
                                                &storage, hours,
                                            );
                                        })
                                        .await;
                                    let _ = this.update(cx, |_this, cx| cx.notify());
                                })
                                .detach();
                            }
                            cx.notify();
                        }),
                    )
                    .child(checkbox_box(self.settings.auto_backup_enabled, theme)),
            ))
            .child({
                let cur_hours = self.settings.auto_backup_interval_hours.max(1);
                let intervals: &[(u32, &str)] = &[
                    (1, "1 小时"),
                    (6, "6 小时"),
                    (12, "12 小时"),
                    (24, "24 小时"),
                    (72, "3 天"),
                    (168, "7 天"),
                ];
                let mut row = div().flex().items_center().gap(px(6.0)).flex_wrap();
                for &(h, label) in intervals {
                    let active = cur_hours == h;
                    row = row.child(
                        div()
                            .id(("bak-interval", h as usize))
                            .px(px(8.0))
                            .py(px(4.0))
                            .rounded(px(5.0))
                            .bg(rgb(if active { theme.accent } else { theme.bg_canvas }))
                            .border_1()
                            .border_color(rgb(if active { theme.accent } else { theme.border }))
                            .text_size(px(11.0))
                            .text_color(rgb(if active { 0xffffff } else { theme.text_primary }))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _window, cx| {
                                    this.settings.auto_backup_interval_hours = h;
                                    this.persist_settings();
                                    cx.notify();
                                }),
                            )
                            .child(label),
                    );
                }
                setting_row("自动备份间隔", "达到间隔时自动创建新备份", theme, row)
            })
            .child(div().pt(px(4.0)).text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("历史备份"))
            .child(list)
    }

    pub(super) fn render_settings_about(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
        let current_ver = env!("CARGO_PKG_VERSION");
        let avail_ver = self.update_available_version.clone();
        let release_url = self
            .update_release_url
            .clone()
            .unwrap_or_else(|| "https://github.com/watersupis/AirTermis/releases".to_string());
        let checking = self.update_checking;
        let oss_items: &[(&str, &str, &str, &str)] = &[
            ("gpui / gpui_platform", "0.3", "Apache-2.0", "Zed 高性能 GPU 加速原生桌面 UI 框架"),
            ("alacritty_terminal", "0.26", "Apache-2.0 / MIT", "VT100 / ANSI 终端模拟器内核"),
            ("portable-pty", "0.9", "MIT", "跨平台本地伪终端 ConPTY / Unix PTY（源自 WezTerm）"),
            ("russh", "0.66", "Apache-2.0", "纯 Rust 异步 SSH2 客户端与端口转发协议栈"),
            ("russh-sftp", "4", "Apache-2.0", "纯 Rust 异步 SFTP 文件传输协议客户端"),
            ("tokio", "1", "MIT", "Rust 异步多线程运行时与网络 I/O 引擎"),
            ("axum", "0.8", "MIT", "轻量级 HTTP/JSON 服务框架（内置 MCP 服务）"),
            ("rusqlite (SQLite)", "0.44", "MIT / Public Domain", "嵌入式本地关系数据库（主机、配置与日志存储）"),
            ("serde / serde_json", "1", "MIT / Apache-2.0", "高性能序列化与 JSON 编解码框架"),
            ("clap", "4", "MIT / Apache-2.0", "命令行参数解析（--mcp-only / --sftp-only）"),
            ("arboard", "3", "MIT / Apache-2.0", "跨平台系统剪贴板读写"),
            ("zip", "9", "MIT", "ZIP 压缩与归档打包（备份与删前本地归档）"),
            ("chrono", "0.4", "MIT / Apache-2.0", "日期与时间处理"),
            ("anyhow", "1", "MIT / Apache-2.0", "错误链与上下文封装"),
            ("parking_lot", "0.13", "MIT / Apache-2.0", "高性能同步互斥锁原语"),
            ("flume", "0.12", "Apache-2.0 / MIT", "多生产者/多消费者异步通道"),
            ("dirs", "7", "MIT / Apache-2.0", "跨平台用户目录与配置路径解析"),
            ("sha2", "0.11", "MIT / Apache-2.0", "SHA-2 哈希与指纹计算"),
            ("uuid", "1", "Apache-2.0 / MIT", "唯一标识符（UUID v4）生成"),
            ("windows-sys", "0.61", "MIT / Apache-2.0", "Windows 原生 Win32 API 绑定"),
            ("Lucide Icons", "SVG", "ISC", "界面线性矢量图标风格参考"),
        ];

        let mut list = div()
            .rounded(px(8.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .flex()
            .flex_col();

        for (idx, (name, ver, license, desc)) in oss_items.iter().enumerate() {
            let mut row = div()
                .px(px(12.0))
                .py(px(8.0))
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(theme.text_primary))
                                        .child(*name),
                                )
                                .child(
                                    div()
                                        .px(px(5.0))
                                        .py(px(1.0))
                                        .rounded(px(4.0))
                                        .bg(rgb(theme.bg_canvas))
                                        .text_size(px(10.0))
                                        .text_color(rgb(theme.text_muted))
                                        .child(format!("v{ver}")),
                                ),
                        )
                        .child(
                            div()
                                .px(px(6.0))
                                .py(px(1.5))
                                .rounded(px(4.0))
                                .bg(rgb(theme.bg_active))
                                .text_size(px(10.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(theme.accent))
                                .child(*license),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(rgb(theme.text_secondary))
                        .child(*desc),
                );
            if idx + 1 < oss_items.len() {
                row = row.border_b_1().border_color(rgb(theme.border));
            }
            list = list.child(row);
        }

        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .p(px(14.0))
                    .rounded(px(8.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .min_w_0()
                                    .child(airtermis_logo_badge(28.0))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .text_base()
                                            .font_weight(FontWeight::BOLD)
                                            .child(div().text_color(rgb(0x0ea5e9)).child("Air"))
                                            .child(
                                                div()
                                                    .text_color(rgb(theme.text_primary))
                                                    .child("Termis"),
                                            )
                                            .child(
                                                div()
                                                    .text_color(rgb(theme.accent))
                                                    .child(">_"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .px(px(6.0))
                                            .py(px(1.5))
                                            .rounded(px(4.0))
                                            .bg(rgb(theme.bg_canvas))
                                            .text_size(px(10.0))
                                            .text_color(rgb(theme.text_secondary))
                                            .child(format!("v{current_ver}")),
                                    )
                                    .child(
                                        div()
                                            .px(px(6.0))
                                            .py(px(1.5))
                                            .rounded(px(4.0))
                                            .bg(rgb(theme.bg_active))
                                            .text_size(px(10.0))
                                            .text_color(rgb(theme.accent))
                                            .child("MIT"),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .flex_shrink_0()
                                    .children(avail_ver.map(|ver| {
                                        let url_c = release_url.clone();
                                        div()
                                            .id("btn-open-release")
                                            .px(px(9.0))
                                            .py(px(4.0))
                                            .rounded(px(6.0))
                                            .bg(rgb(theme.accent))
                                            .text_xs()
                                            .text_color(rgb(0xffffff))
                                            .flex()
                                            .items_center()
                                            .gap(px(4.0))
                                            .cursor_pointer()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _ev, _window, _cx| {
                                                    this.open_external_url(&url_c);
                                                }),
                                            )
                                            .child(icon(ICON_DOWNLOAD, 12.0, 0xffffff))
                                            .child(format!("下载 {ver}"))
                                    }))
                                    .child(
                                        div()
                                            .id("btn-check-upd")
                                            .px(px(9.0))
                                            .py(px(4.0))
                                            .rounded(px(6.0))
                                            .bg(rgb(theme.bg_canvas))
                                            .border_1()
                                            .border_color(rgb(theme.border))
                                            .text_xs()
                                            .text_color(rgb(theme.text_primary))
                                            .flex()
                                            .items_center()
                                            .gap(px(4.0))
                                            .cursor_pointer()
                                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _ev, _window, cx| {
                                                    this.check_for_updates(false, cx);
                                                }),
                                            )
                                            .child(airtermis_ui_kit::refresh_icon(
                                                "upd-check-spin",
                                                12.0,
                                                if checking {
                                                    theme.accent
                                                } else {
                                                    theme.text_secondary
                                                },
                                                checking,
                                            ))
                                            .child(if checking { "检查中..." } else { "检查更新" }),
                                    )
                                    .child(
                                        div()
                                            .id("about-github-btn")
                                            .px(px(9.0))
                                            .py(px(4.0))
                                            .rounded(px(6.0))
                                            .bg(rgb(theme.bg_canvas))
                                            .border_1()
                                            .border_color(rgb(theme.border))
                                            .flex()
                                            .items_center()
                                            .gap(px(4.0))
                                            .text_xs()
                                            .text_color(rgb(theme.text_primary))
                                            .cursor_pointer()
                                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _ev, _window, _cx| {
                                                    this.open_external_url("https://github.com/watersupis/AirTermis");
                                                }),
                                            )
                                            .child(icon(ICON_GITHUB, 12.0, theme.text_primary))
                                            .child("GitHub"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child("原生 Rust + GPUI 桌面端 SSH / SFTP / MCP 终端工作台 · Inspired by HyperShell (MIT)"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(theme.text_muted))
                            .child(format!("开源框架与第三方组件协议（共 {} 项）", oss_items.len())),
                    ),
            )
            .child(list)
    }
}
