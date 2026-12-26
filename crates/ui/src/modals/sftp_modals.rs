//! SFTP 专用弹窗：远程属性与权限修改、删前备份确认、文件冲突决策与哈希校验工具安装确认。

use super::*;

impl HyperShellWorkspace {
    pub(super) fn render_sftp_hash_tool_confirm_modal(
        &self,
        decision: std::sync::Arc<std::sync::atomic::AtomicU8>,
        message: &str,
        install_failed: bool,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        use std::sync::atomic::Ordering;
        let skip = decision.clone();
        let install = decision.clone();
        let mut actions = div().flex().justify_end().gap(px(8.0))
            .child(div().id("sftp-hash-skip").px(px(12.0)).py(px(7.0))
                .rounded(px(6.0)).cursor_pointer().bg(rgb(theme.bg_hover))
                .text_color(rgb(theme.text_primary)).text_xs()
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _ev, _w, cx| {
                    skip.store(2, Ordering::Release);
                    this.modal = ActiveModal::None;
                    cx.notify();
                })).child("暂不配置"));
        if !install_failed {
            actions = actions.child(div().id("sftp-hash-install").px(px(12.0)).py(px(7.0))
                .rounded(px(6.0)).cursor_pointer().bg(rgb(theme.accent))
                .text_color(rgb(theme.bg_canvas)).text_xs()
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _ev, _w, cx| {
                    install.store(1, Ordering::Release);
                    this.modal = ActiveModal::None;
                    cx.notify();
                })).child("尝试安装"));
        }
        actions = actions.child(div().id("sftp-hash-helper").px(px(12.0)).py(px(7.0))
            .rounded(px(6.0)).cursor_pointer().bg(rgb(theme.bg_hover))
            .text_color(rgb(theme.text_primary)).text_xs()
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _ev, _w, cx| {
                if !this.settings.sftp.sha256_helper_path.trim().is_empty() {
                    decision.store(3, Ordering::Release);
                    this.modal = ActiveModal::None;
                    cx.notify();
                    return;
                }
                let rx = cx.prompt_for_paths(PathPromptOptions {
                    files: true, directories: false, multiple: false,
                    prompt: Some("选择可信、适配远端系统的 sha256sum 程序并允许临时上传".into()),
                });
                let decision = decision.clone();
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(Some(paths))) = rx.await {
                        if let Some(path) = paths.first() {
                            let _ = this.update(cx, |this, cx| {
                                if !matches!(&this.modal, ActiveModal::SftpHashToolConfirm { decision: d, .. } if std::sync::Arc::ptr_eq(d, &decision)) {
                                    return;
                                }
                                this.settings.sftp.sha256_helper_path = path.display().to_string();
                                this.persist_settings();
                                decision.store(3, Ordering::Release);
                                this.modal = ActiveModal::None;
                                cx.notify();
                            });
                        }
                    }
                }).detach();
            })).child(if self.settings.sftp.sha256_helper_path.trim().is_empty() {
                "选择并允许临时程序"
            } else { "允许临时程序" }));
        div().w(px(540.0)).p(px(18.0)).rounded(px(12.0))
            .bg(rgb(theme.bg_surface)).border_1().border_color(rgb(theme.border))
            .shadow_lg().flex().flex_col().gap(px(12.0))
            .on_mouse_down(MouseButton::Left, |_ev, _w, cx| cx.stop_propagation())
            .child(div().text_sm().font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme.text_primary)).child("远端缺少 SHA-256 校验工具"))
            .child(div().text_xs().text_color(rgb(theme.text_secondary)).child(message.to_string()))
            .child(div().text_xs().text_color(rgb(theme.text_muted)).child(format!(
                "临时程序：{}", if self.settings.sftp.sha256_helper_path.is_empty() {
                    "尚未选择" } else { &self.settings.sftp.sha256_helper_path })))
            .child(actions)
    }

    pub(super) fn render_sftp_remote_props_modal(
        &self,
        entry: &hypershell_ssh::RemoteFileEntry,
        pending_mode: u32,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let orig_mode = if entry.permissions == 0 {
            if entry.is_dir { 0o755 } else { 0o644 }
        } else {
            entry.permissions & 0o7777
        };
        let is_dirty = (pending_mode & 0o7777) != orig_mode;
        let orig_perm_str = format!(
            "{:04o} ({})",
            orig_mode,
            crate::sftp_ops::format_mode_rwx(orig_mode)
        );
        let pending_perm_str = format!(
            "{:04o} ({})",
            pending_mode & 0o7777,
            crate::sftp_ops::format_mode_rwx(pending_mode)
        );
        let file_type = hypershell_core::resolve_file_type_label(
            &entry.name,
            entry.is_dir,
            self.settings.locale,
            &self.settings.sftp.file_type_mappings,
        );
        let size_human = if entry.size >= 1024 * 1024 * 1024 {
            format!("{:.2} GB ({} 字节)", entry.size as f64 / (1024.0 * 1024.0 * 1024.0), entry.size)
        } else if entry.size >= 1024 * 1024 {
            format!("{:.1} MB ({} 字节)", entry.size as f64 / (1024.0 * 1024.0), entry.size)
        } else if entry.size >= 1024 {
            format!("{:.1} KB ({} 字节)", entry.size as f64 / 1024.0, entry.size)
        } else {
            format!("{} B ({} 字节)", entry.size, entry.size)
        };
        let mtime_str = if entry.modified == 0 {
            "—".to_string()
        } else {
            use chrono::TimeZone;
            chrono::Local
                .timestamp_opt(entry.modified as i64, 0)
                .single()
                .map(|dt| dt.format("%Y年%m月%d日 %H:%M").to_string())
                .unwrap_or_else(|| "—".into())
        };

        let info_row = |label: &'static str, val: String| {
            div()
                .px(px(18.0))
                .py(px(8.0))
                .border_b_1()
                .border_color(rgb(theme.border))
                .flex()
                .items_center()
                .text_xs()
                .child(div().w(px(120.0)).text_color(rgb(theme.text_muted)).child(label))
                .child(div().flex_1().text_color(rgb(theme.text_primary)).child(val))
        };

        let bit_btn = |id: &'static str, label: &'static str, mask: u32| {
            let active = (pending_mode & mask) != 0;
            div()
                .id(id)
                .w(px(32.0))
                .h(px(28.0))
                .rounded(px(6.0))
                .bg(rgb(if active { theme.bg_active } else { theme.bg_surface }))
                .border_1()
                .border_color(rgb(if active { theme.accent } else { theme.border }))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(if active { theme.accent } else { theme.text_muted }))
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, _w, cx| {
                        if let ActiveModal::SftpRemoteProps { ref mut pending_mode, .. } = this.modal {
                            *pending_mode ^= mask;
                            cx.notify();
                        }
                    }),
                )
                .child(label)
        };

        let special_btn = |id: &'static str, label: &'static str, mask: u32| {
            let active = (pending_mode & mask) != 0;
            div()
                .id(id)
                .px(px(10.0))
                .py(px(5.0))
                .rounded(px(6.0))
                .bg(rgb(if active { theme.bg_active } else { theme.bg_surface }))
                .border_1()
                .border_color(rgb(if active { theme.accent } else { theme.border }))
                .text_xs()
                .text_color(rgb(if active { theme.accent } else { theme.text_secondary }))
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _ev, _w, cx| {
                        if let ActiveModal::SftpRemoteProps { ref mut pending_mode, .. } = this.modal {
                            *pending_mode ^= mask;
                            cx.notify();
                        }
                    }),
                )
                .child(label)
        };

        div()
            .w(px(480.0))
            .rounded(px(10.0))
            .overflow_hidden()
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .px(px(18.0))
                    .py(px(14.0))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme.text_primary))
                            .child("属性"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.text_muted))
                            .child(entry.path.clone()),
                    ),
            )
            .child(info_row("文件类型", file_type))
            .child(info_row("大小", size_human))
            .child(info_row("修改时间", mtime_str))
            .child(info_row("权限", orig_perm_str))
            .child(info_row("所有者 UID", entry.uid.to_string()))
            .child(info_row("组 GID", entry.gid.to_string()))
            .child(
                div()
                    .px(px(18.0))
                    .py(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme.text_primary))
                                    .child("编辑权限"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(theme.text_secondary))
                                    .child(pending_perm_str),
                            ),
                    )
                    .child(
                        div()
                            .p(px(12.0))
                            .rounded(px(8.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(10.0))
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_muted))
                                    .child(div().w(px(76.0)))
                                    .child(div().w(px(32.0)).flex().justify_center().child("R"))
                                    .child(div().w(px(32.0)).flex().justify_center().child("W"))
                                    .child(div().w(px(32.0)).flex().justify_center().child("X")),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(div().w(px(76.0)).text_xs().text_color(rgb(theme.text_secondary)).child("所有者"))
                                    .child(bit_btn("perm-ur", "R", 0o400))
                                    .child(bit_btn("perm-uw", "W", 0o200))
                                    .child(bit_btn("perm-ux", "X", 0o100)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(div().w(px(76.0)).text_xs().text_color(rgb(theme.text_secondary)).child("用户组"))
                                    .child(bit_btn("perm-gr", "R", 0o040))
                                    .child(bit_btn("perm-gw", "W", 0o020))
                                    .child(bit_btn("perm-gx", "X", 0o010)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(div().w(px(76.0)).text_xs().text_color(rgb(theme.text_secondary)).child("其他用户"))
                                    .child(bit_btn("perm-or", "R", 0o004))
                                    .child(bit_btn("perm-ow", "W", 0o002))
                                    .child(bit_btn("perm-ox", "X", 0o001)),
                            ),
                    )
                    .child(
                        div()
                            .p(px(10.0))
                            .rounded(px(8.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(rgb(theme.text_muted))
                                    .child("特殊权限位"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(special_btn("perm-suid", "设置 UID", 0o4000))
                                    .child(special_btn("perm-sgid", "设置 GID", 0o2000))
                                    .child(special_btn("perm-sticky", "粘滞位", 0o1000)),
                            ),
                    ),
            )
            .child(
                div()
                    .px(px(18.0))
                    .py(px(10.0))
                    .border_t_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(if is_dirty { theme.accent } else { theme.text_muted }))
                            .child(if is_dirty { "有未应用的权限修改" } else { "权限已是最新状态" }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .id("reset-sftp-chmod")
                                    .px(px(10.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .text_xs()
                                    .text_color(rgb(theme.text_secondary))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _w, cx| {
                                            if let ActiveModal::SftpRemoteProps { ref mut pending_mode, .. } = this.modal {
                                                *pending_mode = orig_mode;
                                                cx.notify();
                                            }
                                        }),
                                    )
                                    .child("还原"),
                            )
                            .child(
                                div()
                                    .id("save-sftp-chmod")
                                    .px(px(14.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(theme.accent))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(0xffffff))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _window, cx| {
                                            this.submit_sftp_chmod(None, cx);
                                        }),
                                    )
                                    .child("应用"),
                            ),
                    ),
            )
            .child(
                div()
                    .px(px(18.0))
                    .py(px(10.0))
                    .border_t_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .justify_end()
                    .child(
                        div()
                            .id("cancel-sftp-chmod")
                            .px(px(14.0))
                            .py(px(5.0))
                            .rounded(px(6.0))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _window, cx| {
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )
                            .child("关闭"),
                    ),
            )
    }

    pub(super) fn render_sftp_delete_confirm_modal(
        &self,
        tab_id: usize,
        is_remote: bool,
        items: &[(String, bool)],
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        let count = items.len();
        let items_backup = items.to_vec();
        let items_direct = items.to_vec();
        div()
            .w(px(380.0))
            .p(px(20.0))
            .rounded(px(10.0))
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme.text_primary))
                    .child("删除"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.text_primary))
                            .child(format!("确定删除 {count} 个项目吗？")),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(theme.text_muted))
                            .child(if is_remote {
                                "请选择删除前是否先打包下载到本地备份目录以防止误删。"
                            } else {
                                "本地文件删除后无法恢复，请确认。"
                            }),
                    ),
            )
            .child(
                div()
                    .pt(px(6.0))
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id("sftp-del-cancel")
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
                                cx.listener(|this, _ev, _w, cx| {
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )
                            .child("取消"),
                    )
                    .children(is_remote.then(|| {
                        div()
                            .id("sftp-del-backup")
                            .px(px(12.0))
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.bg_canvas))
                            .border_1()
                            .border_color(rgb(theme.warning))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(theme.warning))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(theme.bg_hover)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    this.sftp_execute_delete(
                                        tab_id,
                                        true,
                                        items_backup.clone(),
                                        true,
                                        cx,
                                    );
                                }),
                            )
                            .child("备份后删除")
                    }))
                    .child(
                        div()
                            .id("sftp-del-direct")
                            .px(px(14.0))
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .bg(rgb(theme.danger))
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(0xffffff))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _ev, _w, cx| {
                                    this.sftp_execute_delete(
                                        tab_id,
                                        is_remote,
                                        items_direct.clone(),
                                        false,
                                        cx,
                                    );
                                }),
                            )
                            .child("物理删除"),
                    ),
            )
    }

    pub(super) fn render_sftp_conflict_modal(
        &self,
        direction: crate::sftp_ops::SftpTransferDirection,
        target_dir: &str,
        conflicts: &[crate::sftp_ops::ConflictTransferItem],
        decide_each: bool,
        theme: &AppTheme,
        cx: &mut Context<Self>,
    ) -> Div {
        use crate::sftp_ops::{ConflictResolution, SftpTransferDirection};
        let count = conflicts.len();
        let verb = match direction {
            SftpTransferDirection::Upload => "正在上传到",
            SftpTransferDirection::Download => "正在下载到",
            SftpTransferDirection::LocalCopy | SftpTransferDirection::RemoteCopy => "正在复制到",
            SftpTransferDirection::LocalMove | SftpTransferDirection::RemoteMove => "正在移动到",
        };

        let header = div()
            .px(px(18.0))
            .py(px(12.0))
            .border_b_1()
            .border_color(rgb(theme.border))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme.text_primary))
                    .child(format!("{count} 个文件冲突")),
            )
            .child(
                div()
                    .id("conflict-close-x")
                    .p(px(4.0))
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev, _w, cx| {
                            this.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )
                    .child(icon(ICON_CLOSE, 14.0, theme.text_muted)),
            );

        if !decide_each {
            let opt_btn = |id: &'static str, label: &'static str, action: Option<ConflictResolution>| {
                div()
                    .id(id)
                    .w_full()
                    .px(px(14.0))
                    .py(px(10.0))
                    .rounded(px(6.0))
                    .bg(rgb(theme.bg_canvas))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(theme.text_primary))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(theme.bg_hover)).border_color(rgb(theme.accent)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| match action {
                            Some(res) => this.sftp_resolve_conflict_all(res, cx),
                            None => {
                                if let ActiveModal::SftpConflict { ref mut decide_each, .. } = this.modal {
                                    *decide_each = true;
                                    cx.notify();
                                }
                            }
                        }),
                    )
                    .child(label)
            };

            return div()
                .w(px(460.0))
                .rounded(px(10.0))
                .overflow_hidden()
                .bg(rgb(theme.bg_surface))
                .border_1()
                .border_color(rgb(theme.border))
                .shadow_lg()
                .flex()
                .flex_col()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(header)
                .child(
                    div()
                        .p(px(18.0))
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme.text_primary))
                                .child("如何处理这些文件？"),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(rgb(theme.text_muted))
                                .child(format!("{verb} {target_dir} · 目标位置有 {count} 个同名项目。")),
                        )
                        .child(opt_btn("conflict-all-replace", "替换目标中的文件", Some(ConflictResolution::Replace)))
                        .child(opt_btn("conflict-all-skip", "跳过这些文件", Some(ConflictResolution::Skip)))
                        .child(opt_btn("conflict-decide-each", "让我决定每个文件", None)),
                )
                .child(
                    div()
                        .px(px(18.0))
                        .py(px(10.0))
                        .border_t_1()
                        .border_color(rgb(theme.border))
                        .flex()
                        .justify_end()
                        .child(
                            div()
                                .id("conflict-cancel")
                                .px(px(12.0))
                                .py(px(5.0))
                                .rounded(px(6.0))
                                .border_1()
                                .border_color(rgb(theme.border))
                                .text_xs()
                                .text_color(rgb(theme.text_secondary))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _ev, _w, cx| {
                                        this.modal = ActiveModal::None;
                                        cx.notify();
                                    }),
                                )
                                .child("取消"),
                        ),
                );
        }

        // Per-file decision view (图 13)
        let all_decided = conflicts.iter().all(|c| c.resolution.is_some());
        let mut list = div()
            .id("conflict-each-scroll")
            .max_h(px(360.0))
            .overflow_y_scroll()
            .flex()
            .flex_col();

        for (idx, c) in conflicts.iter().enumerate() {
            let cur = c.resolution;
            let choice_btn = |sub: &'static str, label: &'static str, target_res: ConflictResolution| {
                let active = cur == Some(target_res);
                div()
                    .id((sub, idx))
                    .flex_1()
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .bg(rgb(if active { theme.bg_active } else { theme.bg_canvas }))
                    .border_1()
                    .border_color(rgb(if active { theme.accent } else { theme.border }))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
                    .text_color(rgb(if active { theme.accent } else { theme.text_primary }))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(theme.bg_hover)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _ev, _w, cx| {
                            if let ActiveModal::SftpConflict { ref mut conflicts, .. } = this.modal {
                                if let Some(entry) = conflicts.get_mut(idx) {
                                    entry.resolution = Some(target_res);
                                }
                                cx.notify();
                            }
                        }),
                    )
                    .child(label)
            };

            list = list.child(
                div()
                    .px(px(18.0))
                    .py(px(10.0))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text_primary))
                            .child(c.item.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(rgb(theme.text_muted))
                            .child(c.item.dst_path.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(choice_btn("c-rep", "替换", ConflictResolution::Replace))
                            .child(choice_btn("c-skip", "跳过", ConflictResolution::Skip))
                            .child(choice_btn("c-ren", "重命名副本", ConflictResolution::RenameCopy)),
                    ),
            );
        }

        div()
            .w(px(520.0))
            .rounded(px(10.0))
            .overflow_hidden()
            .bg(rgb(theme.bg_surface))
            .border_1()
            .border_color(rgb(theme.border))
            .shadow_lg()
            .flex()
            .flex_col()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(header)
            .child(
                div()
                    .px(px(18.0))
                    .py(px(8.0))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("请分别选择如何处理每个冲突文件。"),
            )
            .child(wrap_v_scroll(
                list,
                &self.scroll_handle("modal:conflict-each"),
                false,
                theme,
            ))
            .child(
                div()
                    .px(px(18.0))
                    .py(px(10.0))
                    .border_t_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .id("conflict-back")
                            .px(px(12.0))
                            .py(px(5.0))
                            .rounded(px(6.0))
                            .border_1()
                            .border_color(rgb(theme.border))
                            .text_xs()
                            .text_color(rgb(theme.text_secondary))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _ev, _w, cx| {
                                    if let ActiveModal::SftpConflict { ref mut decide_each, .. } = this.modal {
                                        *decide_each = false;
                                        cx.notify();
                                    }
                                }),
                            )
                            .child("后退"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .id("conflict-cancel-2")
                                    .px(px(12.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .border_1()
                                    .border_color(rgb(theme.border))
                                    .text_xs()
                                    .text_color(rgb(theme.text_secondary))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _ev, _w, cx| {
                                            this.modal = ActiveModal::None;
                                            cx.notify();
                                        }),
                                    )
                                    .child("取消"),
                            )
                            .child(
                                div()
                                    .id("conflict-continue")
                                    .px(px(14.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(if all_decided { theme.accent } else { theme.border }))
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(if all_decided { 0xffffff } else { theme.text_muted }))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _ev, _w, cx| {
                                            if all_decided {
                                                this.sftp_apply_conflict_decisions(cx);
                                            }
                                        }),
                                    )
                                    .child("继续"),
                            ),
                    ),
            )
    }
}
