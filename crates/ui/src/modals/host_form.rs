//! 新建/编辑 SSH 主机弹窗（含认证方式、私钥快选、标签、环境变量与跳板机）。

use super::*;

impl HyperShellWorkspace {
    pub(super) fn render_host_form_modal(
        &self,
        form: &crate::workspace::HostFormState,
        theme: &AppTheme,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_edit = form.editing_id.is_some();
        let host_name_val = form.name.read(cx).value().to_string();
        let title_str = if is_edit {
            if host_name_val.trim().is_empty() {
                "编辑主机".to_string()
            } else {
                format!("编辑主机: {host_name_val}")
            }
        } else {
            "新建主机".to_string()
        };

        let field = |label: &str, input: gpui::Entity<crate::text_input::TextInput>| {
            div()
                .flex()
                .flex_col()
                .gap(px(5.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(theme.text_primary))
                        .child(label.to_string()),
                )
                .child(input)
        };

        let section_label = |title: &str| {
            div()
                .pt(px(6.0))
                .pb(px(2.0))
                .text_size(px(11.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(theme.text_muted))
                .child(title.to_string())
        };

        // Available SSH keys for dropdown
        let mut scanned_keys = scan_ssh_key_files();
        let cur_key = form.identity_file.read(cx).value().trim().to_string();
        if !cur_key.is_empty() && !scanned_keys.contains(&cur_key) {
            scanned_keys.insert(0, cur_key.clone());
        }
        let mut key_items: Vec<(String, String)> =
            vec![(String::new(), "不使用已保存密钥".to_string())];
        for k in scanned_keys {
            key_items.push((k.clone(), k));
        }

        let auth_method = form.auth_method.clone();
        let auth_method_label = match auth_method.as_str() {
            "password" => "密码",
            "agent" => "SSH Agent",
            _ => "密钥文件",
        };
        let _cur_key_label = if cur_key.is_empty() {
            "不使用已保存密钥".to_string()
        } else {
            cur_key.clone()
        };
        let id_input_for_browse = form.identity_file.clone();
        let key_dd_open = self.open_dropdown_id == Some("host-ssh-key-dd");
        let method_dd_open = self.open_dropdown_id == Some("host-auth-method-dd");

        // Tags chips
        let mut tags_area = div().flex().flex_wrap().gap(px(6.0));
        if self.settings.host_tags_catalog.is_empty() && form.tags.is_empty() {
            tags_area = tags_area.child(
                div()
                    .w_full()
                    .px(px(10.0))
                    .py(px(8.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.bg_canvas))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("尚未定义标签。使用“管理标签”创建可重复使用的标签。"),
            );
        } else {
            let mut all_tags = self.settings.host_tags_catalog.clone();
            for t_tag in &form.tags {
                if !all_tags.contains(t_tag) {
                    all_tags.push(t_tag.clone());
                }
            }
            for (idx, tag_name) in all_tags.into_iter().enumerate() {
                let active = form.tags.contains(&tag_name);
                let tn = tag_name.clone();
                tags_area = tags_area.child(
                    div()
                        .id(("host-tag-chip", idx))
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(4.0))
                        .bg(rgb(if active { theme.bg_active } else { theme.bg_canvas }))
                        .border_1()
                        .border_color(rgb(if active { theme.accent } else { theme.border }))
                        .text_xs()
                        .text_color(rgb(if active { theme.accent } else { theme.text_secondary }))
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _ev, _w, cx| {
                                if let ActiveModal::HostForm(ref mut f) = this.modal {
                                    if let Some(pos) = f.tags.iter().position(|x| x == &tn) {
                                        f.tags.remove(pos);
                                    } else {
                                        f.tags.push(tn.clone());
                                    }
                                    cx.notify();
                                }
                            }),
                        )
                        .child(tag_name),
                );
            }
        }

        // Env vars section
        let mut env_body = div().flex().flex_col().gap(px(6.0));
        if form.env_expanded {
            env_body = env_body.child(
                div()
                    .text_size(px(11.0))
                    .text_color(rgb(theme.text_muted))
                    .child("打开此主机的 SSH 终端会话时应用这些变量。"),
            );
            if form.env_vars.is_empty() {
                env_body = env_body.child(
                    div()
                        .text_size(px(11.0))
                        .text_color(rgb(theme.text_muted))
                        .child("尚未配置变量。"),
                );
            } else {
                for (idx, (k_ent, v_ent)) in form.env_vars.iter().enumerate() {
                    env_body = env_body.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(div().flex_1().child(k_ent.clone()))
                            .child(div().flex_1().child(v_ent.clone()))
                            .child(
                                div()
                                    .id(("host-env-del", idx))
                                    .w(px(26.0))
                                    .h(px(26.0))
                                    .rounded(px(5.0))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _w, cx| {
                                            if let ActiveModal::HostForm(ref mut f) = this.modal {
                                                if idx < f.env_vars.len() {
                                                    f.env_vars.remove(idx);
                                                    cx.notify();
                                                }
                                            }
                                        }),
                                    )
                                    .child(icon(ICON_CLOSE, 11.0, theme.text_muted)),
                            ),
                    );
                }
            }
            env_body = env_body.child(
                div().flex().child(
                    div()
                        .id("host-env-add")
                        .px(px(10.0))
                        .py(px(4.0))
                        .rounded(px(5.0))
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
                                let k = cx.new(|cx| crate::text_input::TextInput::new("KEY", cx));
                                let v = cx.new(|cx| crate::text_input::TextInput::new("VALUE", cx));
                                if let ActiveModal::HostForm(ref mut f) = this.modal {
                                    f.env_vars.push((k, v));
                                    cx.notify();
                                }
                            }),
                        )
                        .child("添加变量"),
                ),
            );
        }

        let mut scroll_body = div()
            .id("host-form-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(20.0))
            .py(px(12.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            // === 连接 ===
            .child(section_label("连接"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child("配置"),
                            )
                            .child(
                                div()
                                    .id("host-manage-profile-btn")
                                    .px(px(8.0))
                                    .py(px(3.0))
                                    .rounded(px(5.0))
                                    .bg(rgb(theme.bg_canvas))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_secondary))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            this.push_toast(
                                                crate::toast::ToastLevel::Info,
                                                "主机配置",
                                                "当前主机直接使用下方独立参数配置",
                                                cx,
                                            );
                                        }),
                                    )
                                    .child("管理配置"),
                            ),
                    )
                    .child(
                        div()
                            .h(px(32.0))
                            .px(px(10.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .child("不使用配置")
                            .child(icon(ICON_CHEVRON_DOWN, 12.0, theme.text_muted)),
                    ),
            )
            .child(field("名称", form.name.clone()))
            .child(field("主机名", form.hostname.clone()))
            .child(
                div()
                    .flex()
                    .gap(px(12.0))
                    .child(div().flex_1().child(field("端口", form.port.clone())))
                    .child(div().flex_1().child(field("用户名", form.username.clone()))),
            )
            // === 身份验证 ===
            .child(div().h(px(1.0)).bg(rgb(theme.border)))
            .child(section_label("身份验证"))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .gap(px(5.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(theme.text_primary))
                            .child("认证方式"),
                    )
                    .child(
                        div()
                            .id("host-auth-method-dd")
                            .w_full()
                            .h(px(32.0))
                            .px(px(10.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(if method_dd_open {
                                theme.accent
                            } else {
                                theme.border
                            }))
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _w, cx| {
                                    cx.stop_propagation();
                                    this.open_dropdown_id =
                                        if this.open_dropdown_id == Some("host-auth-method-dd") {
                                            None
                                        } else {
                                            Some("host-auth-method-dd")
                                        };
                                    cx.notify();
                                }),
                            )
                            .child(auth_method_label)
                            .child(icon(ICON_CHEVRON_DOWN, 12.0, theme.text_muted)),
                    )
                    .children(if method_dd_open {
                        let mut menu = div()
                            .w_full()
                            .p(px(4.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.bg_surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .shadow_md()
                            .flex()
                            .flex_col()
                            .gap(px(2.0));
                        for (idx, (code, lbl)) in [
                            ("key", "密钥文件"),
                            ("password", "密码"),
                            ("agent", "SSH Agent"),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            let sel = auth_method == code;
                            let c_owned = code.to_string();
                            menu = menu.child(
                                div()
                                    .id(("host-auth-method-opt", idx))
                                    .px(px(8.0))
                                    .py(px(5.0))
                                    .rounded(px(4.0))
                                    .bg(rgb(if sel {
                                        theme.bg_active
                                    } else {
                                        theme.bg_surface
                                    }))
                                    .text_xs()
                                    .text_color(rgb(if sel {
                                        theme.accent
                                    } else {
                                        theme.text_primary
                                    }))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _w, cx| {
                                            cx.stop_propagation();
                                            this.open_dropdown_id = None;
                                            if let ActiveModal::HostForm(ref mut f) = this.modal {
                                                f.auth_method = c_owned.clone();
                                            }
                                            cx.notify();
                                        }),
                                    )
                                    .child(lbl),
                            );
                        }
                        Some(menu)
                    } else {
                        None
                    }),
            );

        if auth_method == "key" {
            scroll_body = scroll_body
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
                                .child("私钥文件"),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(div().flex_1().child(form.identity_file.clone()))
                                .child(
                                    div()
                                        .id("host-ssh-key-dd")
                                        .w(px(30.0))
                                        .h(px(30.0))
                                        .rounded(px(6.0))
                                        .bg(rgb(theme.bg_canvas))
                                        .border_1()
                                        .border_color(rgb(if key_dd_open {
                                            theme.accent
                                        } else {
                                            theme.border
                                        }))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _ev, _w, cx| {
                                                cx.stop_propagation();
                                                this.open_dropdown_id =
                                                    if this.open_dropdown_id == Some("host-ssh-key-dd") {
                                                        None
                                                    } else {
                                                        Some("host-ssh-key-dd")
                                                    };
                                                cx.notify();
                                            }),
                                        )
                                        .child(icon(ICON_CHEVRON_DOWN, 12.0, theme.text_muted)),
                                )
                                .child(
                                    div()
                                        .id("host-browse-key-btn")
                                        .w(px(32.0))
                                        .h(px(30.0))
                                        .rounded(px(6.0))
                                        .bg(rgb(theme.bg_canvas))
                                        .border_1()
                                        .border_color(rgb(theme.border))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |_this, _ev, _w, cx| {
                                                let rx = cx.prompt_for_paths(PathPromptOptions {
                                                    files: true,
                                                    directories: false,
                                                    multiple: false,
                                                    prompt: Some("选择 SSH 私钥文件".into()),
                                                });
                                                let ent = id_input_for_browse.clone();
                                                cx.spawn(async move |_this, cx| {
                                                    if let Ok(Ok(Some(paths))) = rx.await {
                                                        if let Some(p) = paths.first() {
                                                            let pstr = p.display().to_string();
                                                            let _ = ent.update(cx, |i, cx| {
                                                                i.set_value(pstr, cx);
                                                            });
                                                        }
                                                    }
                                                })
                                                .detach();
                                            }),
                                        )
                                        .child(icon(ICON_UPLOAD, 13.0, theme.text_secondary)),
                                ),
                        )
                        .children(if key_dd_open {
                            let mut menu = div()
                                .w_full()
                                .p(px(4.0))
                                .rounded(px(6.0))
                                .bg(rgb(theme.bg_surface))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .shadow_md()
                                .flex()
                                .flex_col()
                                .gap(px(2.0));
                            for (idx, (val, lbl)) in key_items.into_iter().enumerate() {
                                let sel = val == cur_key;
                                let v_c = val.clone();
                                menu = menu.child(
                                    div()
                                        .id(("host-ssh-key-opt", idx))
                                        .px(px(8.0))
                                        .py(px(5.0))
                                        .rounded(px(4.0))
                                        .bg(rgb(if sel {
                                            theme.bg_active
                                        } else {
                                            theme.bg_surface
                                        }))
                                        .text_xs()
                                        .text_color(rgb(if sel {
                                            theme.accent
                                        } else {
                                            theme.text_primary
                                        }))
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _ev, _w, cx| {
                                                cx.stop_propagation();
                                                this.open_dropdown_id = None;
                                                if let ActiveModal::HostForm(ref mut f) = this.modal {
                                                    let ent = f.identity_file.clone();
                                                    ent.update(cx, |i, cx| {
                                                        i.set_value(v_c.clone(), cx)
                                                    });
                                                }
                                                cx.notify();
                                            }),
                                        )
                                        .child(lbl),
                                );
                            }
                            Some(menu)
                        } else {
                            None
                        }),
                )
                .child(field("私钥口令 (可选)", form.passphrase.clone()));
        } else if auth_method == "password" {
            scroll_body = scroll_body.child(field("密码", form.password.clone()));
        } else if auth_method == "agent" {
            let agent_detected = {
                #[cfg(windows)]
                {
                    std::path::Path::new(r"\\.\pipe\openssh-ssh-agent").exists()
                }
                #[cfg(not(windows))]
                {
                    std::env::var("SSH_AUTH_SOCK")
                        .map(|s| !s.trim().is_empty())
                        .unwrap_or(false)
                }
            };
            scroll_body = scroll_body.child(
                div()
                    .p(px(10.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.bg_canvas))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(if agent_detected {
                                theme.success
                            } else {
                                theme.warning
                            }))
                            .child(if agent_detected {
                                "● 已检测到系统 SSH Agent 服务"
                            } else {
                                "● 未检测到运行中的系统 SSH Agent"
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child(
                                "SSH Agent 用于委托系统密钥代理（如 Windows OpenSSH Agent / Pageant）托管私钥并自动认证，无需在此填写私钥路径或重复输入口令。当前 Rust SSH 内核尚未接入 Agent 协议，请暂用“密钥文件”或“密码”认证。",
                            ),
                    ),
            );
        }

        // === 组织 ===
        scroll_body = scroll_body
            .child(div().h(px(1.0)).bg(rgb(theme.border)))
            .child(section_label("组织"))
            .child(field("用户组", form.group.clone()))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child("Tags"),
                            )
                            .child(
                                div()
                                    .id("host-manage-tags-btn")
                                    .px(px(8.0))
                                    .py(px(3.0))
                                    .rounded(px(5.0))
                                    .bg(rgb(theme.bg_canvas))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_secondary))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            if let ActiveModal::HostForm(ref mut f) = this.modal {
                                                f.managing_tags = !f.managing_tags;
                                                cx.notify();
                                            }
                                        }),
                                    )
                                    .child("管理标签"),
                            ),
                    )
                    .child(tags_area)
                    .children(if form.managing_tags {
                        Some(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(div().flex_1().child(form.tag_input.clone()))
                                .child(
                                    div()
                                        .id("host-tag-add-confirm")
                                        .px(px(10.0))
                                        .py(px(5.0))
                                        .rounded(px(5.0))
                                        .bg(rgb(theme.accent))
                                        .text_xs()
                                        .text_color(rgb(0xffffff))
                                        .cursor_pointer()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _ev, _w, cx| {
                                                let new_tag = if let ActiveModal::HostForm(ref f) =
                                                    this.modal
                                                {
                                                    f.tag_input.read(cx).value().trim().to_string()
                                                } else {
                                                    String::new()
                                                };
                                                if !new_tag.is_empty() {
                                                    if !this
                                                        .settings
                                                        .host_tags_catalog
                                                        .contains(&new_tag)
                                                    {
                                                        this.settings
                                                            .host_tags_catalog
                                                            .push(new_tag.clone());
                                                        this.persist_settings();
                                                    }
                                                    if let ActiveModal::HostForm(ref mut f) =
                                                        this.modal
                                                    {
                                                        if !f.tags.contains(&new_tag) {
                                                            f.tags.push(new_tag);
                                                        }
                                                        let inp = f.tag_input.clone();
                                                        inp.update(cx, |i, cx| {
                                                            i.set_value(String::new(), cx)
                                                        });
                                                    }
                                                    cx.notify();
                                                }
                                            }),
                                        )
                                        .child("添加"),
                                ),
                        )
                    } else {
                        None
                    })
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child(if form.tags.is_empty() {
                                "未选择标签。".to_string()
                            } else {
                                format!("已选择: {}", form.tags.join(", "))
                            }),
                    ),
            )
            // === 高级 ===
            .child(div().h(px(1.0)).bg(rgb(theme.border)))
            .child(section_label("高级"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .id("host-env-toggle")
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _w, cx| {
                                    if let ActiveModal::HostForm(ref mut f) = this.modal {
                                        f.env_expanded = !f.env_expanded;
                                        cx.notify();
                                    }
                                }),
                            )
                            .child(icon(
                                if form.env_expanded {
                                    ICON_CHEVRON_DOWN
                                } else {
                                    ICON_CHEVRON_RIGHT
                                },
                                12.0,
                                theme.text_muted,
                            ))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.text_primary))
                                    .child("环境变量"),
                            ),
                    )
                    .child(env_body),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(field("跳板机 (ProxyJump)", form.proxy_jump.clone()))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child("SSH 跳板链。多级跳板请用逗号分隔（例如 bastion1,bastion2）。"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(theme.text_primary))
                            .child("保活间隔"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(div().flex_1().child(form.keepalive_secs.clone()))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(theme.text_secondary))
                                    .child("秒"),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child("留空使用默认值 (30 秒)，设为 0 可禁用。"),
                    ),
            )
            .child(
                div()
                    .id("host-chk-reconnect")
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _w, cx| {
                            if let ActiveModal::HostForm(ref mut f) = this.modal {
                                f.auto_reconnect = !f.auto_reconnect;
                                cx.notify();
                            }
                        }),
                    )
                    .child(checkbox_box(form.auto_reconnect, theme))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .child("断开后自动重连"),
                    ),
            )
            .child(
                div()
                    .id("host-chk-tmux")
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _w, cx| {
                            if let ActiveModal::HostForm(ref mut f) = this.modal {
                                f.detect_tmux = !f.detect_tmux;
                                cx.notify();
                            }
                        }),
                    )
                    .child(checkbox_box(form.detect_tmux, theme))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .child("连接后检测 tmux 会话"),
                    ),
            )
            .child(
                div()
                    .id("host-chk-runcmd")
                    .flex()
                    .items_start()
                    .gap(px(8.0))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _w, cx| {
                            if let ActiveModal::HostForm(ref mut f) = this.modal {
                                f.show_running_cmd = !f.show_running_cmd;
                                cx.notify();
                            }
                        }),
                    )
                    .child(div().pt(px(2.0)).child(checkbox_box(form.show_running_cmd, theme)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(theme.text_primary))
                                    .child("在标签页标题显示运行中的命令"),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_muted))
                                    .child("会话打开时向 bash/zsh 发送一行钩子命令。"),
                            ),
                    ),
            );

        div()
            .w(px(540.0))
            .max_h(px(680.0))
            .rounded(px(12.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .flex()
            .flex_col()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .px(px(20.0))
                    .py(px(14.0))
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
                            .child(title_str),
                    )
                    .child(
                        div()
                            .id("close-host-modal")
                            .p(px(4.0))
                            .cursor_pointer()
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
            .child(wrap_v_scroll(
                scroll_body,
                &self.scroll_handle("modal:host-editor"),
                true,
                theme,
            ))
            .child(
                div()
                    .px(px(20.0))
                    .py(px(12.0))
                    .border_t_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .id("save-host-btn")
                                    .px(px(14.0))
                                    .py(px(6.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme.bg_active))
                                    .border_1()
                                    .border_color(rgb(theme.accent))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(theme.accent))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.save_host_form(cx);
                                        }),
                                    )
                                    .child(if is_edit { "更新主机" } else { "添加主机" }),
                            )
                            .child(
                                div()
                                    .id("cancel-host-btn")
                                    .px(px(12.0))
                                    .py(px(6.0))
                                    .rounded(px(6.0))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .text_xs()
                                    .text_color(rgb(theme.text_secondary))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.modal = ActiveModal::None;
                                            cx.notify();
                                        }),
                                    )
                                    .child(t(locale, "Cancel")),
                            ),
                    )
                    .child(if is_edit {
                        div()
                            .id("delete-host-btn")
                            .px(px(12.0))
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .border_1()
                            .border_color(rgb(theme.danger))
                            .text_xs()
                            .text_color(rgb(theme.danger))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.delete_editing_host(cx);
                                }),
                            )
                            .child(t(locale, "Delete"))
                    } else {
                        div().id("delete-host-placeholder")
                    }),
            )
    }
}
