//! SFTP 设置分页（初始目录、并发/断点续传、自定义文件类型、删前备份目录）。

use super::*;

impl OxTermisWorkspace {
    pub(super) fn render_settings_sftp(&self, theme: &AppTheme, cx: &mut Context<Self>) -> Div {
        let ka = self.settings.sftp_keepalive_secs;
        let fc = self.settings.sftp_file_concurrency;
        let ct = self.settings.sftp_chunk_threads;
        let local_init_for_browse = self.sftp_default_local_dir_input.clone();
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(div().text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("初始目录"))
            .child(
                div()
                    .p(px(10.0))
                    .rounded(px(8.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child("打开双栏 SFTP 时自动定位的默认本地与远程目录（留空则使用默认主目录 / 根目录）"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .w(px(86.0))
                                    .text_xs()
                                    .text_color(rgb(theme.text_secondary))
                                    .child("本地初始目录"),
                            )
                            .child(div().flex_1().child(self.sftp_default_local_dir_input.clone()))
                            .child(
                                div()
                                    .id("sftp-init-local-browse")
                                    .px(px(9.0))
                                    .py(px(5.0))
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
                                        cx.listener(move |_this, _ev, _w, cx| {
                                            let rx = cx.prompt_for_paths(PathPromptOptions {
                                                files: false,
                                                directories: true,
                                                multiple: false,
                                                prompt: Some("选择 SFTP 本地初始目录".into()),
                                            });
                                            let ent = local_init_for_browse.clone();
                                            cx.spawn(async move |this, cx| {
                                                if let Ok(Ok(Some(paths))) = rx.await {
                                                    if let Some(p) = paths.first() {
                                                        let s = p.display().to_string();
                                                        let _ = ent.update(cx, |i, cx| {
                                                            i.set_value(s.clone(), cx);
                                                        });
                                                        let _ = this.update(cx, |this, cx| {
                                                            this.settings.sftp.default_local_dir = s;
                                                            this.persist_settings();
                                                            this.push_toast(
                                                                crate::toast::ToastLevel::Success,
                                                                "已保存初始目录",
                                                                "本地初始目录已更新",
                                                                cx,
                                                            );
                                                        });
                                                    }
                                                }
                                            })
                                            .detach();
                                        }),
                                    )
                                    .child("浏览"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .w(px(86.0))
                                    .text_xs()
                                    .text_color(rgb(theme.text_secondary))
                                    .child("远程初始目录"),
                            )
                            .child(div().flex_1().child(self.sftp_default_remote_dir_input.clone()))
                            .child(
                                div()
                                    .id("sftp-init-dirs-save")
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
                                            this.settings.sftp.default_local_dir = this
                                                .sftp_default_local_dir_input
                                                .read(cx)
                                                .value()
                                                .trim()
                                                .to_string();
                                            this.settings.sftp.default_remote_dir = this
                                                .sftp_default_remote_dir_input
                                                .read(cx)
                                                .value()
                                                .trim()
                                                .to_string();
                                            this.persist_settings();
                                            this.push_toast(
                                                crate::toast::ToastLevel::Success,
                                                "已保存 SFTP 初始目录",
                                                "新打开的 SFTP 双栏将自动定位到所设目录",
                                                cx,
                                            );
                                            cx.notify();
                                        }),
                                    )
                                    .child("保存"),
                            ),
                    ),
            )
            .child(div().pt(px(4.0)).text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("文件浏览器"))
            .child(setting_row(
                "允许同一主机打开多个 SFTP 浏览器",
                "每次点击 SFTP 打开新标签，而非复用已有标签",
                theme,
                toggle_switch("sw-sftp-multi", self.settings.sftp_allow_multiple, theme)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _window, cx| {
                            this.settings.sftp_allow_multiple = !this.settings.sftp_allow_multiple;
                            this.persist_settings();
                            cx.notify();
                        }),
                    ),
            ))
            .child(setting_row(
                "显示隐藏文件",
                "在 SFTP 本地与远程文件列表中显示以 . 开头的隐藏文件",
                theme,
                toggle_switch("sw-sftp-hid", self.settings.sftp_show_hidden, theme).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _ev, _window, cx| {
                        this.settings.sftp_show_hidden = !this.settings.sftp_show_hidden;
                        this.persist_settings();
                        cx.notify();
                    }),
                ),
            ))
            .child(setting_row(
                "保活间隔（秒）",
                "SFTP 持久连接池心跳保活间隔",
                theme,
                self.render_select_dropdown(
                    "cycle-sftp-ka",
                    ka,
                    vec![(0u32, "关闭"), (15, "15 秒"), (30, "30 秒"), (60, "60 秒")],
                    theme,
                    cx,
                    |this, val, cx| {
                        this.settings.sftp_keepalive_secs = val;
                        this.persist_settings();
                        cx.notify();
                    },
                ),
            ))
            .child(div().pt(px(6.0)).text_size(px(11.0)).text_color(rgb(theme.text_muted)).child("传输"))
            .child(setting_row(
                "自动隐藏已完成的传输",
                "所有传输任务完成后自动收起传输状态条",
                theme,
                toggle_switch("sw-sftp-autohide", self.settings.sftp_auto_hide_transfers, theme)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _window, cx| {
                            this.settings.sftp_auto_hide_transfers =
                                !this.settings.sftp_auto_hide_transfers;
                            this.persist_settings();
                            cx.notify();
                        }),
                    ),
            ))
            .child(setting_row(
                "并发文件传输数",
                "同时传输的最大文件数量（1 - 4）",
                theme,
                self.render_select_dropdown(
                    "cycle-sftp-fc",
                    fc,
                    vec![(1u8, "1 个"), (2, "2 个"), (3, "3 个"), (4, "4 个")],
                    theme,
                    cx,
                    |this, val, cx| {
                        this.settings.sftp_file_concurrency = val;
                        this.settings.sftp.max_concurrent_transfers = val as u32;
                        this.persist_settings();
                        cx.notify();
                    },
                ),
            ))
            .child(setting_row(
                "传输后 SHA-256 校验",
                "上传/下载完成后比对本地与远端 SHA-256；若远端未安装校验工具不阻断传输，并在传输框顶部给出红字安装建议，校验通过后自动消失",
                theme,
                toggle_switch("sw-sftp-sha256", self.settings.sftp.verify_upload_sha256, theme)
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _ev, _w, cx| {
                        this.settings.sftp.verify_upload_sha256 = !this.settings.sftp.verify_upload_sha256;
                        this.persist_settings();
                        cx.notify();
                    })),
            ))
            .child(setting_row(
                "临时 SHA-256 程序",
                "选择可信且适配远端系统/CPU 的 sha256sum 兼容程序；首次提示中授权后临时上传，用后删除",
                theme,
                div().flex().gap(px(6.0))
                    .child(div().id("sftp-sha256-browse").px(px(9.0)).py(px(5.0))
                        .rounded(px(5.0)).cursor_pointer().bg(rgb(theme.bg_hover))
                        .text_xs().text_color(rgb(theme.text_primary))
                        .on_mouse_down(MouseButton::Left, cx.listener(|_this, _ev, _w, cx| {
                            let rx = cx.prompt_for_paths(PathPromptOptions {
                                files: true, directories: false, multiple: false,
                                prompt: Some("选择适配远端系统的 sha256sum 程序".into()),
                            });
                            cx.spawn(async move |this, cx| {
                                if let Ok(Ok(Some(paths))) = rx.await {
                                    if let Some(path) = paths.first() {
                                        let _ = this.update(cx, |this, cx| {
                                            this.settings.sftp.sha256_helper_path = path.display().to_string();
                                            this.persist_settings();
                                            cx.notify();
                                        });
                                    }
                                }
                            }).detach();
                        })).child(if self.settings.sftp.sha256_helper_path.is_empty() { "选择程序" } else { "更换程序" }))
                    .child(div().id("sftp-sha256-clear").px(px(9.0)).py(px(5.0))
                        .rounded(px(5.0)).cursor_pointer().bg(rgb(theme.bg_hover))
                        .text_xs().text_color(rgb(theme.text_primary))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _ev, _w, cx| {
                            this.settings.sftp.sha256_helper_path.clear();
                            this.sftp_hash_helpers.clear();
                            this.persist_settings();
                            cx.notify();
                        })).child("清除")),
            ))
            .child(div().text_xs().text_color(rgb(theme.text_muted))
                .child(self.settings.sftp.sha256_helper_path.clone()))
            .child(setting_row(
                "断点续传",
                "上传或下载中断后自动从已传输字节偏移量继续",
                theme,
                toggle_switch("sw-sftp-resume", self.settings.sftp.enable_resume, theme)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _window, cx| {
                            this.settings.sftp.enable_resume = !this.settings.sftp.enable_resume;
                            this.persist_settings();
                            cx.notify();
                        }),
                    ),
            ))
            .child(setting_row(
                "分块传输大小",
                "流式分块读写缓冲区大小（越大吞吐越高）",
                theme,
                self.render_select_dropdown(
                    "cycle-sftp-chunk",
                    self.settings.sftp.chunk_size_kb,
                    vec![
                        (64u32, "64 KB"),
                        (128, "128 KB"),
                        (256, "256 KB"),
                        (512, "512 KB"),
                        (1024, "1024 KB"),
                    ],
                    theme,
                    cx,
                    |this, val, cx| {
                        this.settings.sftp.chunk_size_kb = val;
                        this.persist_settings();
                        cx.notify();
                    },
                ),
            ))
            .child(setting_row(
                "传输线程数",
                "单个大文件分片并行传输线程数",
                theme,
                self.render_select_dropdown(
                    "cycle-sftp-ct",
                    ct,
                    vec![(1u8, "1 线程"), (2, "2 线程"), (4, "4 线程")],
                    theme,
                    cx,
                    |this, val, cx| {
                        this.settings.sftp_chunk_threads = val;
                        this.persist_settings();
                        cx.notify();
                    },
                ),
            ))
            .child(
                div()
                    .pt(px(6.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child("删除恢复备份目录"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(div().flex_1().child(self.sftp_backup_dir_input.clone()))
                            .child(
                                div()
                                    .id("save-sftp-backup-dir")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(5.0))
                                    .bg(rgb(theme.accent))
                                    .text_xs()
                                    .text_color(rgb(0xffffff))
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            let val = this.sftp_backup_dir_input.read(cx).value().trim().to_string();
                                            this.settings.sftp.backup_dir = val;
                                            this.persist_settings();
                                            this.push_toast(
                                                crate::toast::ToastLevel::Success,
                                                "已保存备份目录",
                                                this.settings.sftp.resolved_backup_dir().display().to_string(),
                                                cx,
                                            );
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(ICON_FOLDER, 12.0, 0xffffff))
                                    .child("保存"),
                            ),
                    ),
            )
            .child({
                let mut mappings_box = div()
                    .pt(px(8.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child("文件类型映射（用于 SFTP 属性与单栏类型列）"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(div().w(px(110.0)).child(self.sftp_ext_input.clone()))
                            .child(div().flex_1().child(self.sftp_label_input.clone()))
                            .child(
                                div()
                                    .id("add-sftp-filetype")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(5.0))
                                    .bg(rgb(theme.accent))
                                    .text_xs()
                                    .text_color(rgb(0xffffff))
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            let raw_ext = this.sftp_ext_input.read(cx).value().trim().to_string();
                                            let raw_lbl = this.sftp_label_input.read(cx).value().trim().to_string();
                                            if raw_ext.is_empty() || raw_lbl.is_empty() {
                                                this.push_toast(
                                                    crate::toast::ToastLevel::Warning,
                                                    "请填写完整",
                                                    "扩展名和类型名称均不能为空",
                                                    cx,
                                                );
                                                return;
                                            }
                                            let ext = if raw_ext.starts_with('.') {
                                                raw_ext.to_ascii_lowercase()
                                            } else {
                                                format!(".{}", raw_ext.to_ascii_lowercase())
                                            };
                                            if let Some(existing) = this
                                                .settings
                                                .sftp
                                                .file_type_mappings
                                                .iter_mut()
                                                .find(|m| m.extension.eq_ignore_ascii_case(&ext))
                                            {
                                                existing.label_zh = raw_lbl.clone();
                                                existing.label_en = raw_lbl.clone();
                                                existing.label = raw_lbl.clone();
                                            } else {
                                                this.settings.sftp.file_type_mappings.insert(
                                                    0,
                                                    oxtermis_core::FileTypeMapping {
                                                        extension: ext.clone(),
                                                        label_zh: raw_lbl.clone(),
                                                        label_en: raw_lbl.clone(),
                                                        label: raw_lbl.clone(),
                                                    },
                                                );
                                            }
                                            this.sftp_ext_input.update(cx, |i, cx| i.set_value("", cx));
                                            this.sftp_label_input.update(cx, |i, cx| i.set_value("", cx));
                                            this.persist_settings();
                                            this.push_toast(
                                                crate::toast::ToastLevel::Success,
                                                "已保存文件类型",
                                                format!("{ext} -> {raw_lbl}"),
                                                cx,
                                            );
                                            cx.notify();
                                        }),
                                    )
                                    .child(icon(ICON_PLUS, 12.0, 0xffffff))
                                    .child("新增/更新"),
                            ),
                    );

                let mut chips = div().flex().flex_wrap().gap(px(5.0));
                let cur_locale = self.settings.locale;
                for (idx, m) in self.settings.sftp.file_type_mappings.iter().enumerate() {
                    let ext_del = m.extension.clone();
                    let disp_label = m.display_label(cur_locale).to_string();
                    chips = chips.child(
                        div()
                            .px(px(7.0))
                            .py(px(3.0))
                            .rounded(px(4.0))
                            .bg(rgb(theme.bg_surface))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .text_size(px(10.5))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.accent))
                                    .child(m.extension.clone()),
                            )
                            .child(div().text_color(rgb(theme.text_secondary)).child(disp_label))
                            .child(
                                div()
                                    .id(("del-sftp-ft", idx))
                                    .text_color(rgb(theme.text_muted))
                                    .cursor_pointer()
                                    .hover(move |s| s.text_color(rgb(theme.danger)))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _w, cx| {
                                            this.settings
                                                .sftp
                                                .file_type_mappings
                                                .retain(|x| x.extension != ext_del);
                                            this.persist_settings();
                                            cx.notify();
                                        }),
                                    )
                                    .child("×"),
                            ),
                    );
                }
                mappings_box = mappings_box.child(chips);
                mappings_box
            })
            .child(
                div()
                    .mt(px(4.0))
                    .p(px(10.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.bg_surface))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .text_size(px(11.0))
                    .text_color(rgb(theme.text_muted))
                    .child("独立 SFTP 启动模式：oxtermis.exe --sftp-only [--host <主机名>]"),
            )
    }

}
