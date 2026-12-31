//! SFTP 远程压缩/解压与删前打包本地备份删除引擎。

use super::*;

impl AirTermisWorkspace {
    pub(crate) fn sftp_extract_remote(
        &mut self,
        tab_id: usize,
        archive_path: String,
        into_subdir: bool,
        cx: &mut Context<Self>,
    ) {
        let Some((Some(host_id), remote_dir)) = self
            .sftp_state(tab_id)
            .map(|s| (s.host_id.clone(), s.remote_dir.clone()))
        else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        let dest_dir = if into_subdir {
            let fname = archive_path.rsplit('/').next().unwrap_or("extracted");
            let stem = fname
                .trim_end_matches(".tar.gz")
                .trim_end_matches(".tar.bz2")
                .trim_end_matches(".tar.xz")
                .trim_end_matches(".tgz")
                .trim_end_matches(".zip")
                .trim_end_matches(".tar")
                .trim_end_matches(".gz");
            let base = remote_dir.trim_end_matches('/');
            if base.is_empty() {
                format!("/{stem}")
            } else {
                format!("{base}/{stem}")
            }
        } else {
            remote_dir
        };
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.remote_loading = true;
            s.status = format!("正在解压 {archive_path}...");
        }
        cx.notify();
        let dest_c = dest_dir.clone();
        let arch_c = archive_path.clone();
        cx.spawn(async move |this, cx| {
            let res = airtermis_ssh::spawn_sftp(async move {
                airtermis_ssh::sftp::sftp_extract_archive_async(&host, &arch_c, &dest_c).await
            })
            .await
            .and_then(|inner| inner);
            let _ = this.update(cx, |this, cx| {
                if let Some(s) = this.sftp_state_mut(tab_id) {
                    s.remote_loading = false;
                }
                match res {
                    Ok(_) => {
                        this.sftp_push_log(tab_id, format!("[解压] {archive_path} -> {dest_dir}"));
                        this.push_toast(
                            ToastLevel::Success,
                            "解压完成",
                            format!("已解压到 {dest_dir}"),
                            cx,
                        );
                        this.sftp_refresh_remote(tab_id, cx);
                    }
                    Err(e) => {
                        let emsg = format!("{e:#}");
                        if let Some(s) = this.sftp_state_mut(tab_id) {
                            s.status = format!("解压失败: {emsg}");
                        }
                        this.push_toast(ToastLevel::Error, "解压失败", emsg, cx);
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    pub(crate) fn sftp_compress_remote(
        &mut self,
        tab_id: usize,
        names: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        if names.is_empty() {
            return;
        }
        let Some((Some(host_id), remote_dir)) = self
            .sftp_state(tab_id)
            .map(|s| (s.host_id.clone(), s.remote_dir.clone()))
        else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        let archive_name = format!("{}.tar.gz", names[0]);
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.remote_loading = true;
            s.status = format!("正在压缩为 {archive_name}...");
        }
        cx.notify();
        let arch_c = archive_name.clone();
        cx.spawn(async move |this, cx| {
            let res = airtermis_ssh::spawn_sftp(async move {
                airtermis_ssh::sftp::sftp_compress_paths_async(&host, &remote_dir, &names, &arch_c)
                    .await
            })
            .await
            .and_then(|inner| inner);
            let _ = this.update(cx, |this, cx| {
                if let Some(s) = this.sftp_state_mut(tab_id) {
                    s.remote_loading = false;
                }
                match res {
                    Ok(_) => {
                        this.sftp_push_log(tab_id, format!("[压缩] {archive_name}"));
                        this.push_toast(
                            ToastLevel::Success,
                            "压缩完成",
                            format!("已生成压缩包 {archive_name}"),
                            cx,
                        );
                        this.sftp_refresh_remote(tab_id, cx);
                    }
                    Err(e) => {
                        let emsg = format!("{e:#}");
                        this.push_toast(ToastLevel::Error, "压缩失败", emsg, cx);
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    pub(crate) fn sftp_open_delete_confirm(
        &mut self,
        tab_id: usize,
        is_remote: bool,
        items: Vec<(String, bool)>,
        cx: &mut Context<Self>,
    ) {
        if items.is_empty() {
            return;
        }
        self.modal = ActiveModal::SftpDeleteConfirm {
            tab_id,
            is_remote,
            items,
        };
        cx.notify();
    }

    pub(crate) fn sftp_execute_delete(
        &mut self,
        tab_id: usize,
        is_remote: bool,
        items: Vec<(String, bool)>,
        with_backup: bool,
        cx: &mut Context<Self>,
    ) {
        self.modal = ActiveModal::None;
        if !is_remote {
            let mut ok_cnt = 0usize;
            let mut first_err: Option<String> = None;
            for (path_str, is_dir) in &items {
                let p = PathBuf::from(path_str);
                let r = if *is_dir {
                    std::fs::remove_dir_all(&p)
                } else {
                    std::fs::remove_file(&p)
                };
                match r {
                    Ok(()) => {
                        ok_cnt += 1;
                        self.sftp_record_op(tab_id, "本地删除", path_str.clone(), true);
                    }
                    Err(e) => {
                        self.sftp_record_op(tab_id, "本地删除", format!("{path_str}: {e}"), false);
                        if first_err.is_none() {
                            first_err = Some(format!("{path_str}: {e}"));
                        }
                    }
                }
            }
            if let Some(s) = self.sftp_state_mut(tab_id) {
                s.local_entries = list_local_dir(&s.local_dir);
                s.selected_local = None;
                s.selected_local_set.clear();
            }
            if let Some(err) = first_err {
                self.push_toast(ToastLevel::Error, "本地删除部分失败", err, cx);
            } else {
                self.push_toast(
                    ToastLevel::Success,
                    "本地删除成功",
                    format!("已删除 {ok_cnt} 个项目"),
                    cx,
                );
            }
            cx.notify();
            return;
        }

        let Some(Some(host_id)) = self.sftp_state(tab_id).map(|s| s.host_id.clone()) else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        let backup_dir = self.settings.sftp.resolved_backup_dir();
        let count = items.len();
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.remote_loading = true;
            s.status = if with_backup {
                format!("正在备份并删除 {count} 个项目...")
            } else {
                format!("正在物理删除 {count} 个项目...")
            };
        }
        cx.notify();

        let items_summary = items
            .iter()
            .map(|(p, is_dir)| {
                let kind = if *is_dir { "[文件夹]" } else { "[文件]" };
                format!("{kind} {p}")
            })
            .collect::<Vec<_>>()
            .join(", ");
        let items_detail_lines = items
            .iter()
            .map(|(p, is_dir)| {
                let kind = if *is_dir { "文件夹" } else { "文件" };
                format!("- [{kind}] {p}")
            })
            .collect::<Vec<_>>()
            .join("\n");
        let items_for_bg = items.clone();
        cx.spawn(async move |this, cx| {
            let res: Result<Option<PathBuf>, String> = airtermis_ssh::spawn_sftp(async move {
                if with_backup {
                    airtermis_ssh::sftp::sftp_backup_and_delete_async(&host, &items_for_bg, &backup_dir)
                        .await
                        .map(Some)
                        .map_err(|e| format!("{e:#}"))
                } else {
                    for (path, is_dir) in &items_for_bg {
                        airtermis_ssh::sftp::sftp_remove_async(&host, path, *is_dir)
                            .await
                            .map_err(|e| format!("{path}: {e:#}"))?;
                    }
                    Ok(None)
                }
            })
            .await
            .unwrap_or_else(|e| Err(format!("{e:#}")));
            let _ = this.update(cx, |this, cx| {
                if let Some(s) = this.sftp_state_mut(tab_id) {
                    s.remote_loading = false;
                    s.selected_remote = None;
                    s.selected_remote_set.clear();
                }
                match res {
                    Ok(Some(backup_path)) => {
                        let msg = format!(
                            "已备份至 {} 并删除 {count} 个项目: {items_summary}",
                            backup_path.display()
                        );
                        let undo_entry = SftpUndoEntry::RestoreRemoteBackup {
                            backup_path: backup_path.clone(),
                        };
                        if let Some(s) = this.sftp_state_mut(tab_id) {
                            s.undo_stack.push(undo_entry.clone());
                        }
                        this.sftp_record_op_with_undo(
                            tab_id,
                            "备份删除",
                            msg.clone(),
                            true,
                            Some(undo_entry),
                        );
                        let _ = this.storage.append_log(
                            "INFO",
                            "sftp",
                            &format!("[备份删除明细] 共 {count} 项 (备份: {})", backup_path.display()),
                            Some(&format!(
                                "备份文件: {}\n删除明细 ({count} 项):\n{items_detail_lines}",
                                backup_path.display()
                            )),
                        );
                        this.refresh_logs(cx);
                        this.push_toast(
                            ToastLevel::Success,
                            "备份后删除完成",
                            format!("已删除 {count} 项: {items_summary}"),
                            cx,
                        );
                        this.sftp_refresh_remote(tab_id, cx);
                    }
                    Ok(None) => {
                        let msg = format!("已物理删除 {count} 个项目: {items_summary}");
                        this.sftp_record_op(tab_id, "物理删除", msg.clone(), true);
                        let _ = this.storage.append_log(
                            "WARN",
                            "sftp",
                            &format!("[物理删除明细] 共 {count} 项"),
                            Some(&format!("删除明细 ({count} 项):\n{items_detail_lines}")),
                        );
                        this.refresh_logs(cx);
                        this.push_toast(ToastLevel::Success, "删除成功", msg, cx);
                        this.sftp_refresh_remote(tab_id, cx);
                    }
                    Err(e) => {
                        this.sftp_record_op(
                            tab_id,
                            if with_backup { "备份删除" } else { "物理删除" },
                            format!("失败 ({items_summary}): {e}"),
                            false,
                        );
                        this.push_toast(
                            ToastLevel::Error,
                            if with_backup { "备份后删除失败" } else { "删除失败" },
                            e,
                            cx,
                        );
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }
}
