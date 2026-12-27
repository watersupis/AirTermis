//! SFTP 批量传输、冲突检测/决策、本地/远程复制移动与双向同步执行引擎。

use super::*;

impl OxTermisWorkspace {
    pub(super) fn sftp_dispatch_conflict_or_run(
        &mut self,
        tab_id: usize,
        direction: SftpTransferDirection,
        target_dir: String,
        items: Vec<PendingTransferItem>,
        remote_existing_names: Option<std::collections::HashSet<String>>,
        cx: &mut Context<Self>,
    ) {
        let mut non_conflicts = Vec::new();
        let mut conflicts = Vec::new();
        for item in items {
            let exists = if direction.is_remote_dst() {
                remote_existing_names
                    .as_ref()
                    .map(|set| set.contains(&item.name))
                    .unwrap_or(false)
            } else {
                PathBuf::from(&item.dst_path).exists()
            };
            if exists {
                conflicts.push(ConflictTransferItem {
                    item,
                    resolution: None,
                });
            } else {
                non_conflicts.push(item);
            }
        }
        if conflicts.is_empty() {
            self.sftp_run_transfer_batch(tab_id, direction, target_dir, non_conflicts, cx);
        } else {
            self.modal = ActiveModal::SftpConflict {
                tab_id,
                direction,
                target_dir,
                non_conflicts,
                conflicts,
                decide_each: false,
            };
            cx.notify();
        }
    }

    pub(crate) fn sftp_queue_transfers(
        &mut self,
        tab_id: usize,
        direction: SftpTransferDirection,
        target_dir: String,
        items: Vec<PendingTransferItem>,
        cx: &mut Context<Self>,
    ) {
        if items.is_empty() {
            return;
        }
        let Some(state) = self.sftp_state(tab_id) else {
            return;
        };
        if !direction.is_remote_dst() {
            self.sftp_dispatch_conflict_or_run(tab_id, direction, target_dir, items, None, cx);
            return;
        }
        if target_dir == state.remote_dir {
            let names: std::collections::HashSet<String> = state
                .remote_entries
                .iter()
                .map(|e| e.name.clone())
                .collect();
            self.sftp_dispatch_conflict_or_run(tab_id, direction, target_dir, items, Some(names), cx);
            return;
        }
        // Target is a remote subdirectory different from current remote_dir: fetch its listing first
        let Some(host_id) = state.host_id.clone() else {
            self.sftp_dispatch_conflict_or_run(tab_id, direction, target_dir, items, None, cx);
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            self.sftp_dispatch_conflict_or_run(tab_id, direction, target_dir, items, None, cx);
            return;
        };
        let td_bg = target_dir.clone();
        cx.spawn(async move |this, cx| {
            let names = cx
                .background_executor()
                .spawn(async move {
                    sftp_list_dir(&host, &td_bg)
                        .map(|entries| entries.into_iter().map(|e| e.name).collect())
                        .unwrap_or_default()
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.sftp_dispatch_conflict_or_run(
                    tab_id,
                    direction,
                    target_dir,
                    items,
                    Some(names),
                    cx,
                );
            });
        })
        .detach();
    }

    pub(crate) fn sftp_resolve_conflict_all(
        &mut self,
        resolution: ConflictResolution,
        cx: &mut Context<Self>,
    ) {
        let modal = std::mem::replace(&mut self.modal, ActiveModal::None);
        let ActiveModal::SftpConflict {
            tab_id,
            direction,
            target_dir,
            mut non_conflicts,
            conflicts,
            ..
        } = modal
        else {
            return;
        };
        let is_remote_dst = direction.is_remote_dst();
        let mut used_dsts: std::collections::HashSet<String> = non_conflicts
            .iter()
            .map(|it| it.dst_path.clone())
            .collect();
        for c in conflicts {
            match resolution {
                ConflictResolution::Replace => {
                    used_dsts.insert(c.item.dst_path.clone());
                    non_conflicts.push(c.item);
                }
                ConflictResolution::Skip => {}
                ConflictResolution::RenameCopy => {
                    let mut it = c.item;
                    let mut cand = make_copy_path(&it.dst_path, is_remote_dst);
                    while used_dsts.contains(&cand)
                        || (!is_remote_dst && PathBuf::from(&cand).exists())
                    {
                        cand = make_copy_path(&cand, is_remote_dst);
                    }
                    it.dst_path = cand.clone();
                    used_dsts.insert(cand);
                    it.name = it
                        .dst_path
                        .rsplit(['/', '\\'])
                        .next()
                        .unwrap_or(&it.name)
                        .to_string();
                    non_conflicts.push(it);
                }
            }
        }
        if non_conflicts.is_empty() {
            self.push_toast(ToastLevel::Info, "已跳过所有冲突文件", "没有需要处理的文件", cx);
            cx.notify();
            return;
        }
        self.sftp_run_transfer_batch(tab_id, direction, target_dir, non_conflicts, cx);
    }

    pub(crate) fn sftp_apply_conflict_decisions(&mut self, cx: &mut Context<Self>) {
        let modal = std::mem::replace(&mut self.modal, ActiveModal::None);
        let ActiveModal::SftpConflict {
            tab_id,
            direction,
            target_dir,
            mut non_conflicts,
            conflicts,
            ..
        } = modal
        else {
            return;
        };
        let is_remote_dst = direction.is_remote_dst();
        let mut used_dsts: std::collections::HashSet<String> = non_conflicts
            .iter()
            .map(|it| it.dst_path.clone())
            .collect();
        for c in conflicts {
            match c.resolution.unwrap_or(ConflictResolution::Skip) {
                ConflictResolution::Replace => {
                    used_dsts.insert(c.item.dst_path.clone());
                    non_conflicts.push(c.item);
                }
                ConflictResolution::Skip => {}
                ConflictResolution::RenameCopy => {
                    let mut it = c.item;
                    let mut cand = make_copy_path(&it.dst_path, is_remote_dst);
                    while used_dsts.contains(&cand)
                        || (!is_remote_dst && PathBuf::from(&cand).exists())
                    {
                        cand = make_copy_path(&cand, is_remote_dst);
                    }
                    it.dst_path = cand.clone();
                    used_dsts.insert(cand);
                    it.name = it
                        .dst_path
                        .rsplit(['/', '\\'])
                        .next()
                        .unwrap_or(&it.name)
                        .to_string();
                    non_conflicts.push(it);
                }
            }
        }
        if non_conflicts.is_empty() {
            self.push_toast(ToastLevel::Info, "已跳过所有冲突文件", "没有需要处理的文件", cx);
            cx.notify();
            return;
        }
        self.sftp_run_transfer_batch(tab_id, direction, target_dir, non_conflicts, cx);
    }

    pub(crate) fn sftp_run_transfer_batch(
        &mut self,
        tab_id: usize,
        direction: SftpTransferDirection,
        target_dir: String,
        items: Vec<PendingTransferItem>,
        cx: &mut Context<Self>,
    ) {
        if items.is_empty() {
            return;
        }
        let Some((Some(host_id), local_dir_str)) = self
            .sftp_state(tab_id)
            .map(|s| (s.host_id.clone(), s.local_dir.display().to_string()))
        else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };

        let batch_id = self.next_toast_id.wrapping_add(10_000);
        self.next_toast_id = self.next_toast_id.wrapping_add(1);
        let paused = Arc::new(AtomicBool::new(false));
        let cancelled = Arc::new(AtomicBool::new(false));
        let transfer_items: Vec<SftpTransferItem> = items
            .iter()
            .map(|it| SftpTransferItem {
                name: it.name.clone(),
                dst_path: it.dst_path.clone(),
                total_bytes: it.total_bytes,
                done_bytes: 0,
                status: TransferItemStatus::Pending,
            })
            .collect();
        let (src_summary, dst_summary) = match direction {
            SftpTransferDirection::Upload
            | SftpTransferDirection::LocalCopy
            | SftpTransferDirection::LocalMove => (local_dir_str, target_dir.clone()),
            SftpTransferDirection::Download
            | SftpTransferDirection::RemoteCopy
            | SftpTransferDirection::RemoteMove => (
                self.sftp_state(tab_id)
                    .map(|s| s.remote_dir.clone())
                    .unwrap_or_else(|| "/".into()),
                target_dir.clone(),
            ),
        };
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.active_transfer = Some(SftpTransferBatch {
                id: batch_id,
                direction,
                src_summary,
                dst_summary,
                paused: paused.clone(),
                cancelled: cancelled.clone(),
                minimized: false,
                details_expanded: false,
                items: transfer_items,
            });
        }
        cx.notify();

        let verify_sha = matches!(
            direction,
            SftpTransferDirection::Upload | SftpTransferDirection::Download
        ) && self.settings.sftp.verify_upload_sha256;
        let verify_uploads = direction == SftpTransferDirection::Upload && verify_sha;
        let helper_path = self.sftp_hash_helpers.get(&host.id).cloned();
        let sha_verified_ok = Arc::new(AtomicBool::new(false));
        let sha_missing_cmd: Arc<std::sync::Mutex<Option<String>>> =
            Arc::new(std::sync::Mutex::new(None));
        let host_id_for_sha = host.id.clone();
        let host_name_for_sha = host.name.clone();
        let resume = self.settings.sftp.enable_resume;
        let chunk_kb = self.settings.sftp.chunk_size_kb.clamp(32, 2048);
        let concurrency = self.settings.sftp.max_concurrent_transfers.clamp(1, 4) as usize;
        let progress_counters: Vec<Arc<AtomicU64>> = items
            .iter()
            .map(|_| Arc::new(AtomicU64::new(0)))
            .collect();
        let total_counters: Vec<Arc<AtomicU64>> = items
            .iter()
            .map(|it| Arc::new(AtomicU64::new(it.total_bytes)))
            .collect();

        // Spawn UI progress poller while batch is active
        let poll_progress = progress_counters.clone();
        let poll_totals = total_counters.clone();
        let poll_cancel = cancelled.clone();
        let done_flag = Arc::new(AtomicBool::new(false));
        let done_flag_poll = done_flag.clone();
        cx.spawn(async move |this, cx| {
            while !done_flag_poll.load(Ordering::Relaxed) && !poll_cancel.load(Ordering::Relaxed) {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(120))
                    .await;
                let keep = this.update(cx, |this, cx| {
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        if let Some(ref mut batch) = s.active_transfer {
                            if batch.id == batch_id {
                                for (i, it) in batch.items.iter_mut().enumerate() {
                                    if let Some(c) = poll_progress.get(i) {
                                        let v = c.load(Ordering::Relaxed);
                                        if v > it.done_bytes {
                                            it.done_bytes = v;
                                        }
                                    }
                                    if let Some(t) = poll_totals.get(i) {
                                        let tv = t.load(Ordering::Relaxed);
                                        if tv > 0 {
                                            it.total_bytes = tv;
                                        }
                                    }
                                }
                                cx.notify();
                                return true;
                            }
                        }
                    }
                    false
                });
                if !matches!(keep, Ok(true)) {
                    break;
                }
            }
        })
        .detach();

        // Execute items in batches of `concurrency`
        let total_count = items.len();
        cx.spawn(async move |this, cx| {
            let mut ok_count = 0usize;
            let mut fail_reasons: Vec<String> = Vec::new();
            let mut succeeded_dsts: Vec<String> = Vec::new();

            let (mut temporary_tool, helper_error) = if verify_uploads {
                if let Some(path) = helper_path {
                    let helper_host = host.clone();
                    match cx.background_executor().spawn(async move {
                        TemporarySha256Tool::upload(&helper_host, &path)
                    }).await {
                        Ok(tool) => (Some(Arc::new(tool)), None),
                        Err(err) => (None, Some(format!("临时 SHA-256 程序上传失败: {err:#}"))),
                    }
                } else { (None, None) }
            } else { (None, None) };

            for chunk_start in (0..total_count).step_by(concurrency) {
                if cancelled.load(Ordering::Relaxed) {
                    break;
                }
                while paused.load(Ordering::Relaxed) && !cancelled.load(Ordering::Relaxed) {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(150))
                        .await;
                }
                let chunk_end = (chunk_start + concurrency).min(total_count);
                let _ = this.update(cx, |this, cx| {
                    if let Some(s) = this.sftp_state_mut(tab_id) {
                        if let Some(ref mut batch) = s.active_transfer {
                            if batch.id == batch_id {
                                for i in chunk_start..chunk_end {
                                    if let Some(it) = batch.items.get_mut(i) {
                                        it.status = TransferItemStatus::Running;
                                    }
                                }
                                cx.notify();
                            }
                        }
                    }
                });

                enum TransferTaskHandle {
                    Sftp(oxtermis_ssh::SftpTask<(usize, String, Result<u64, String>)>),
                    Bg(gpui::Task<(usize, String, Result<u64, String>)>),
                }

                let mut handles: Vec<TransferTaskHandle> = Vec::new();
                for idx in chunk_start..chunk_end {
                    let it = items[idx].clone();
                    let host_c = host.clone();
                    let p_counter = progress_counters[idx].clone();
                    let t_counter = total_counters[idx].clone();
                    let tool = temporary_tool.clone();
                    let helper_error = helper_error.clone();
                    let sha_ok_flag = sha_verified_ok.clone();
                    let sha_miss_slot = sha_missing_cmd.clone();
                    let handle = match direction {
                        SftpTransferDirection::Upload => {
                            let bg_exec = cx.background_executor().clone();
                            let task = oxtermis_ssh::spawn_sftp(async move {
                                let src = PathBuf::from(&it.src_path);
                                let upload_res = oxtermis_ssh::sftp_upload_file_with_progress_async(
                                    &host_c,
                                    &src,
                                    &it.dst_path,
                                    resume,
                                    chunk_kb,
                                    move |done, tot| {
                                        p_counter.store(done, Ordering::Relaxed);
                                        t_counter.store(tot, Ordering::Relaxed);
                                    },
                                )
                                .await;
                                let res: Result<u64, String> = match upload_res {
                                    Err(e) => Err(format!("{e:#}")),
                                    Ok(bytes) if !verify_sha => Ok(bytes),
                                    Ok(bytes) => {
                                        let dst = it.dst_path.clone();
                                        bg_exec
                                            .spawn(async move {
                                                let local_hash = sftp_local_file_sha256(&src)?;
                                                if let Some(error) = helper_error {
                                                    anyhow::bail!("文件已上传，但未校验：{error}");
                                                }
                                                let remote_opt = if let Some(tool) = tool {
                                                    Some(tool.file_sha256(&dst)?)
                                                } else {
                                                    sftp_remote_file_sha256(&host_c, &dst)?
                                                };
                                                match remote_opt {
                                                    Some(remote_hash) => {
                                                        if local_hash != remote_hash {
                                                            anyhow::bail!(
                                                                "SHA-256 不匹配（本地 {local_hash}，远端 {remote_hash}）"
                                                            );
                                                        }
                                                        sha_ok_flag.store(true, Ordering::Relaxed);
                                                        Ok(bytes)
                                                    }
                                                    None => {
                                                        let need_probe = sha_miss_slot
                                                            .lock()
                                                            .map(|g| g.is_none())
                                                            .unwrap_or(false);
                                                        if need_probe {
                                                            let cmd = oxtermis_ssh::sftp::sftp_detect_sha256_install_cmd(&host_c);
                                                            if let Ok(mut g) = sha_miss_slot.lock() {
                                                                *g = Some(cmd);
                                                            }
                                                        }
                                                        // 非强制：远端无 SHA-256 工具时不阻断上传成功，仅记录提醒
                                                        Ok(bytes)
                                                    }
                                                }
                                            })
                                            .await
                                            .map_err(|e| format!("{e:#}"))
                                    }
                                };
                                (idx, it.name, res)
                            });
                            TransferTaskHandle::Sftp(task)
                        }
                        SftpTransferDirection::Download => {
                            let bg_exec = cx.background_executor().clone();
                            let task = oxtermis_ssh::spawn_sftp(async move {
                                let dst = PathBuf::from(&it.dst_path);
                                let dl_res = oxtermis_ssh::sftp_download_file_with_progress_async(
                                    &host_c,
                                    &it.src_path,
                                    &dst,
                                    resume,
                                    chunk_kb,
                                    move |done, tot| {
                                        p_counter.store(done, Ordering::Relaxed);
                                        t_counter.store(tot, Ordering::Relaxed);
                                    },
                                )
                                .await;
                                let res: Result<u64, String> = match dl_res {
                                    Err(e) => Err(format!("{e:#}")),
                                    Ok(bytes) if !verify_sha => Ok(bytes),
                                    Ok(bytes) => {
                                        let src_remote = it.src_path.clone();
                                        bg_exec
                                            .spawn(async move {
                                                let local_hash = sftp_local_file_sha256(&dst)?;
                                                match sftp_remote_file_sha256(&host_c, &src_remote)? {
                                                    Some(remote_hash) => {
                                                        if local_hash != remote_hash {
                                                            anyhow::bail!(
                                                                "SHA-256 不匹配（本地 {local_hash}，远端 {remote_hash}）"
                                                            );
                                                        }
                                                        sha_ok_flag.store(true, Ordering::Relaxed);
                                                        Ok(bytes)
                                                    }
                                                    None => {
                                                        let need_probe = sha_miss_slot
                                                            .lock()
                                                            .map(|g| g.is_none())
                                                            .unwrap_or(false);
                                                        if need_probe {
                                                            let cmd = oxtermis_ssh::sftp::sftp_detect_sha256_install_cmd(&host_c);
                                                            if let Ok(mut g) = sha_miss_slot.lock() {
                                                                *g = Some(cmd);
                                                            }
                                                        }
                                                        Ok(bytes)
                                                    }
                                                }
                                            })
                                            .await
                                            .map_err(|e| format!("{e:#}"))
                                    }
                                };
                                (idx, it.name, res)
                            });
                            TransferTaskHandle::Sftp(task)
                        }
                        other_dir => {
                            let task = cx.background_executor().spawn(async move {
                                let res: Result<u64, String> = match other_dir {
                                    SftpTransferDirection::Upload
                                    | SftpTransferDirection::Download => unreachable!(),
                                    SftpTransferDirection::LocalCopy => {
                                let src_p = PathBuf::from(&it.src_path);
                                let dst_p = PathBuf::from(&it.dst_path);
                                if src_p == dst_p {
                                    Ok(it.total_bytes)
                                } else {
                                    if dst_p.exists() {
                                        if dst_p.is_dir() {
                                            let _ = std::fs::remove_dir_all(&dst_p);
                                        } else {
                                            let _ = std::fs::remove_file(&dst_p);
                                        }
                                    }
                                    copy_local_recursive(&src_p, &dst_p)
                                        .map(|()| {
                                            p_counter.store(it.total_bytes, Ordering::Relaxed);
                                            it.total_bytes
                                        })
                                        .map_err(|e| format!("{e}"))
                                }
                            }
                            SftpTransferDirection::LocalMove => {
                                let src_p = PathBuf::from(&it.src_path);
                                let dst_p = PathBuf::from(&it.dst_path);
                                if src_p == dst_p {
                                    Ok(it.total_bytes)
                                } else {
                                    if dst_p.exists() {
                                        if dst_p.is_dir() {
                                            let _ = std::fs::remove_dir_all(&dst_p);
                                        } else {
                                            let _ = std::fs::remove_file(&dst_p);
                                        }
                                    }
                                    std::fs::rename(&src_p, &dst_p)
                                        .map(|()| {
                                            p_counter.store(it.total_bytes, Ordering::Relaxed);
                                            it.total_bytes
                                        })
                                        .map_err(|e| format!("{e}"))
                                }
                            }
                            SftpTransferDirection::RemoteCopy => {
                                if it.src_path == it.dst_path {
                                    Ok(it.total_bytes)
                                } else {
                                    let cmd = format!(
                                        "cp -rf -- {} {}",
                                        shell_quote_single(&it.src_path),
                                        shell_quote_single(&it.dst_path)
                                    );
                                    match exec_ssh_command(&host_c, &cmd, 120) {
                                        Ok(out) if out.exit_code == 0 => {
                                            p_counter.store(it.total_bytes, Ordering::Relaxed);
                                            Ok(it.total_bytes)
                                        }
                                        _ => sftp_read_file(&host_c, &it.src_path)
                                            .and_then(|data| {
                                                let len = data.len() as u64;
                                                sftp_write_file(&host_c, &it.dst_path, &data)
                                                    .map(|()| {
                                                        p_counter.store(len, Ordering::Relaxed);
                                                        len
                                                    })
                                            })
                                            .map_err(|e| format!("{e:#}")),
                                    }
                                }
                            }
                            SftpTransferDirection::RemoteMove => {
                                if it.src_path == it.dst_path {
                                    Ok(it.total_bytes)
                                } else {
                                    let first_try = sftp_rename(&host_c, &it.src_path, &it.dst_path);
                                    let final_res = if first_try.is_ok() {
                                        first_try
                                    } else {
                                        // SFTP v3 rename fails if destination exists; remove existing destination and retry
                                        let rm_cmd = format!(
                                            "rm -rf -- {}",
                                            shell_quote_single(&it.dst_path)
                                        );
                                        let rm_ok = exec_ssh_command(&host_c, &rm_cmd, 60)
                                            .map(|o| o.exit_code == 0)
                                            .unwrap_or(false);
                                        if !rm_ok {
                                            let _ = sftp_remove(&host_c, &it.dst_path, false);
                                        }
                                        sftp_rename(&host_c, &it.src_path, &it.dst_path)
                                    };
                                    final_res
                                        .map(|()| {
                                            p_counter.store(it.total_bytes, Ordering::Relaxed);
                                            it.total_bytes
                                        })
                                        .map_err(|e| format!("{e:#}"))
                                }
                            }
                        };
                                (idx, it.name, res)
                            });
                            TransferTaskHandle::Bg(task)
                        }
                    };
                    handles.push(handle);
                }

                for h in handles {
                    let (idx, name, res) = match h {
                        TransferTaskHandle::Sftp(t) => match t.await {
                            Ok(v) => v,
                            Err(e) => (0, "SFTP 任务".to_string(), Err(format!("{e:#}"))),
                        },
                        TransferTaskHandle::Bg(t) => t.await,
                    };
                    let _ = this.update(cx, |this, cx| {
                        let total_for_rec = items.get(idx).map(|it| it.total_bytes).unwrap_or(0);
                        let act = direction.action_label();
                        let (status, done_for_rec) = match &res {
                            Ok(bytes) => {
                                ok_count += 1;
                                let mut undo_entry: Option<SftpUndoEntry> = None;
                                let mut cmd_str = format!("{name} ({bytes} B)");
                                if let Some(it_ref) = items.get(idx) {
                                    succeeded_dsts.push(it_ref.dst_path.clone());
                                    if matches!(
                                        direction,
                                        SftpTransferDirection::LocalMove
                                            | SftpTransferDirection::RemoteMove
                                            | SftpTransferDirection::LocalCopy
                                            | SftpTransferDirection::RemoteCopy
                                    ) {
                                        cmd_str = format!("{} -> {}", it_ref.src_path, it_ref.dst_path);
                                    }
                                    if it_ref.src_path != it_ref.dst_path {
                                        if matches!(direction, SftpTransferDirection::LocalMove) {
                                            undo_entry = Some(SftpUndoEntry::RenameLocal {
                                                old_path: PathBuf::from(&it_ref.src_path),
                                                new_path: PathBuf::from(&it_ref.dst_path),
                                            });
                                        } else if matches!(direction, SftpTransferDirection::RemoteMove) {
                                            undo_entry = Some(SftpUndoEntry::RenameRemote {
                                                old_path: it_ref.src_path.clone(),
                                                new_path: it_ref.dst_path.clone(),
                                            });
                                        }
                                    }
                                }
                                if let Some(ref u) = undo_entry {
                                    if let Some(s) = this.sftp_state_mut(tab_id) {
                                        s.undo_stack.push(u.clone());
                                    }
                                }
                                this.sftp_record_op_with_undo(tab_id, act, cmd_str, true, undo_entry);
                                (TransferItemStatus::Done, (*bytes).max(total_for_rec))
                            }
                            Err(e) => {
                                fail_reasons.push(format!("{name}: {e}"));
                                this.sftp_record_op(tab_id, act, format!("{name}: {e}"), false);
                                (TransferItemStatus::Failed(e.clone()), 0)
                            }
                        };
                        if let Some(s) = this.sftp_state_mut(tab_id) {
                            s.transfer_history.insert(
                                0,
                                SftpTransferRecord {
                                    direction,
                                    name: name.clone(),
                                    done_bytes: done_for_rec,
                                    total_bytes: total_for_rec.max(done_for_rec),
                                    status: status.clone(),
                                },
                            );
                            if s.transfer_history.len() > 200 {
                                s.transfer_history.truncate(200);
                            }
                            if let Some(ref mut batch) = s.active_transfer {
                                if batch.id == batch_id {
                                    if let Some(it) = batch.items.get_mut(idx) {
                                        if let Ok(b) = res {
                                            it.done_bytes = b.max(it.total_bytes);
                                        }
                                        it.status = status;
                                    }
                                }
                            }
                        }
                        cx.notify();
                    });
                }
            }

            if let Some(tool) = temporary_tool.take() {
                let result = cx.background_executor().spawn(async move {
                    let mut tool = Arc::try_unwrap(tool)
                        .map_err(|_| anyhow::anyhow!("临时 SHA-256 程序仍在使用"))?;
                    tool.cleanup()
                }).await;
                if let Err(err) = result {
                    fail_reasons.push(format!("临时 SHA-256 程序清理失败: {err:#}"));
                }
            }
            done_flag.store(true, Ordering::Relaxed);
            let was_cancelled = cancelled.load(Ordering::Relaxed);
            let missing_sha_cmd = sha_missing_cmd.lock().ok().and_then(|g| g.clone());
            let verified_sha_ok = sha_verified_ok.load(Ordering::Relaxed);
            let _ = this.update(cx, |this, cx| {
                if let Some(install_cmd) = missing_sha_cmd {
                    this.sftp_missing_sha_hosts
                        .insert(host_id_for_sha.clone(), install_cmd.clone());
                    this.push_toast(
                        ToastLevel::Warning,
                        "远端未发现 SHA-256 工具（未阻断传输）",
                        format!(
                            "{host_name_for_sha} 未安装 SHA-256 工具，建议安装：{install_cmd}"
                        ),
                        cx,
                    );
                } else if verified_sha_ok {
                    this.sftp_missing_sha_hosts.remove(&host_id_for_sha);
                }
                let auto_hide = this.settings.sftp_auto_hide_transfers;
                if let Some(s) = this.sftp_state_mut(tab_id) {
                    if matches!(
                        direction,
                        SftpTransferDirection::LocalMove | SftpTransferDirection::RemoteMove
                    ) && ok_count > 0
                    {
                        s.clipboard = None;
                    }
                    if !direction.is_remote_dst() {
                        s.active_pane_is_remote = false;
                        let target_pb = PathBuf::from(&target_dir);
                        if target_pb.is_dir() && s.local_dir != target_pb {
                            s.local_history.truncate(s.local_history_idx + 1);
                            s.local_history.push(target_pb.clone());
                            s.local_history_idx = s.local_history.len().saturating_sub(1);
                            s.local_dir = target_pb.clone();
                            let disp = target_pb.display().to_string();
                            let inp = s.local_path_input.clone();
                            inp.update(cx, |i, cx| i.set_value(disp, cx));
                        }
                        s.local_entries = list_local_dir(&s.local_dir);
                        if !succeeded_dsts.is_empty() {
                            s.selected_local_set.clear();
                            for d in &succeeded_dsts {
                                let p = PathBuf::from(d);
                                s.selected_local_set.insert(p.clone());
                                s.selected_local = Some(p);
                            }
                        }
                    } else {
                        s.active_pane_is_remote = true;
                        if !succeeded_dsts.is_empty() {
                            if s.remote_dir != target_dir {
                                s.remote_history.truncate(s.remote_history_idx + 1);
                                s.remote_history.push(target_dir.clone());
                                s.remote_history_idx = s.remote_history.len().saturating_sub(1);
                                s.remote_dir = target_dir.clone();
                                let inp = s.remote_path_input.clone();
                                let td = target_dir.clone();
                                inp.update(cx, |i, cx| i.set_value(td, cx));
                            }
                            s.selected_remote_set.clear();
                            for d in &succeeded_dsts {
                                s.selected_remote_set.insert(d.clone());
                                s.selected_remote = Some(d.clone());
                            }
                        }
                    }
                    if auto_hide {
                        s.active_transfer = None;
                    }
                }
                if direction.is_remote_dst() {
                    this.sftp_refresh_remote(tab_id, cx);
                }
                let action_word = direction.action_label();
                if was_cancelled {
                    this.push_toast(
                        ToastLevel::Warning,
                        format!("{action_word}已取消"),
                        format!("已完成 {ok_count}/{total_count} 个文件"),
                        cx,
                    );
                } else if fail_reasons.is_empty() {
                    this.push_toast(
                        ToastLevel::Success,
                        format!("{action_word}完成"),
                        format!("成功{action_word} {ok_count} 个文件到 {target_dir}"),
                        cx,
                    );
                } else {
                    this.push_toast(
                        ToastLevel::Error,
                        format!("{action_word}部分失败 ({}/{total_count})", fail_reasons.len()),
                        fail_reasons.first().cloned().unwrap_or_default(),
                        cx,
                    );
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn sftp_queue_local_paths_upload(
        &mut self,
        tab_id: usize,
        target_dir: String,
        items: Vec<(PathBuf, String, u64)>,
        cx: &mut Context<Self>,
    ) {
        let base = target_dir.trim_end_matches('/');
        let mut pending = Vec::new();
        fn walk_local(dir: &std::path::Path, remote_prefix: &str, out: &mut Vec<PendingTransferItem>) {
            let Ok(rd) = std::fs::read_dir(dir) else {
                return;
            };
            for ent in rd.flatten() {
                let p = ent.path();
                let name = ent.file_name().to_string_lossy().into_owned();
                let rpath = format!("{remote_prefix}/{name}");
                if p.is_dir() {
                    walk_local(&p, &rpath, out);
                } else if p.is_file() {
                    let sz = ent.metadata().map(|m| m.len()).unwrap_or(0);
                    out.push(PendingTransferItem {
                        name,
                        src_path: p.display().to_string(),
                        dst_path: rpath,
                        total_bytes: sz,
                    });
                }
            }
        }
        for (lpath, name, sz) in items {
            let dst = if base.is_empty() {
                format!("/{name}")
            } else {
                format!("{base}/{name}")
            };
            if lpath.is_dir() {
                walk_local(&lpath, &dst, &mut pending);
            } else if lpath.is_file() {
                pending.push(PendingTransferItem {
                    name,
                    src_path: lpath.display().to_string(),
                    dst_path: dst,
                    total_bytes: sz,
                });
            }
        }
        if pending.is_empty() {
            self.push_toast(
                ToastLevel::Info,
                "无可上传文件",
                "所选目录中没有文件可上传",
                cx,
            );
            return;
        }
        self.sftp_queue_transfers(tab_id, SftpTransferDirection::Upload, target_dir, pending, cx);
    }

    pub(crate) fn sftp_move_remote_items(
        &mut self,
        tab_id: usize,
        target_dir: String,
        items: Vec<(String, String)>,
        cx: &mut Context<Self>,
    ) {
        if items.is_empty() {
            return;
        }
        let Some(Some(host_id)) = self.sftp_state(tab_id).map(|s| s.host_id.clone()) else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        let base = target_dir.trim_end_matches('/');
        let pairs: Vec<(String, String)> = items
            .into_iter()
            .filter_map(|(src, name)| {
                let dst = if base.is_empty() {
                    format!("/{name}")
                } else {
                    format!("{base}/{name}")
                };
                if src == dst || src == target_dir {
                    None
                } else {
                    Some((src, dst))
                }
            })
            .collect();
        if pairs.is_empty() {
            return;
        }
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.remote_loading = true;
        }
        cx.notify();
        let td = target_dir.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let mut moved = Vec::new();
                    let mut errs = Vec::new();
                    for (src, dst) in pairs {
                        match sftp_rename(&host, &src, &dst) {
                            Ok(()) => moved.push((src, dst)),
                            Err(e) => errs.push(format!("{src}: {e:#}")),
                        }
                    }
                    (moved, errs)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let (moved, errs) = res;
                if let Some(s) = this.sftp_state_mut(tab_id) {
                    s.remote_loading = false;
                    if !moved.is_empty() {
                        if s.remote_dir != td {
                            s.remote_history.truncate(s.remote_history_idx + 1);
                            s.remote_history.push(td.clone());
                            s.remote_history_idx = s.remote_history.len().saturating_sub(1);
                            s.remote_dir = td.clone();
                            let inp = s.remote_path_input.clone();
                            let td_c = td.clone();
                            inp.update(cx, |i, cx| i.set_value(td_c, cx));
                        }
                        s.selected_remote_set.clear();
                        for (src, dst) in &moved {
                            s.undo_stack.push(SftpUndoEntry::RenameRemote {
                                old_path: src.clone(),
                                new_path: dst.clone(),
                            });
                            s.selected_remote_set.insert(dst.clone());
                            s.selected_remote = Some(dst.clone());
                        }
                    }
                }
                if !moved.is_empty() {
                    let msg = format!("已移动 {} 个项目到 {td}", moved.len());
                    let undo = if moved.len() == 1 {
                        SftpUndoEntry::RenameRemote {
                            old_path: moved[0].0.clone(),
                            new_path: moved[0].1.clone(),
                        }
                    } else {
                        SftpUndoEntry::Batch(
                            moved
                                .iter()
                                .map(|(s, d)| SftpUndoEntry::RenameRemote {
                                    old_path: s.clone(),
                                    new_path: d.clone(),
                                })
                                .collect(),
                        )
                    };
                    this.sftp_record_op_with_undo(tab_id, "远程移动", msg.clone(), true, Some(undo));
                    this.push_toast(ToastLevel::Success, "移动完成", msg, cx);
                }
                if let Some(first_err) = errs.first() {
                    this.push_toast(ToastLevel::Error, "移动失败", first_err.clone(), cx);
                }
                this.sftp_refresh_remote(tab_id, cx);
            });
        })
        .detach();
    }

    pub(crate) fn sftp_move_local_items(
        &mut self,
        tab_id: usize,
        target_dir: PathBuf,
        items: Vec<(PathBuf, String)>,
        cx: &mut Context<Self>,
    ) {
        let mut moved: Vec<(PathBuf, PathBuf)> = Vec::new();
        let mut first_err: Option<String> = None;
        for (src, name) in items {
            let dst = target_dir.join(&name);
            if src == dst || src == target_dir {
                continue;
            }
            match std::fs::rename(&src, &dst) {
                Ok(()) => moved.push((src, dst)),
                Err(e) => {
                    self.sftp_record_op(
                        tab_id,
                        "本地移动",
                        format!("{} -> {} ({e})", src.display(), dst.display()),
                        false,
                    );
                    if first_err.is_none() {
                        first_err = Some(format!("{name}: {e}"));
                    }
                }
            }
        }
        if !moved.is_empty() {
            if let Some(s) = self.sftp_state_mut(tab_id) {
                if s.local_dir != target_dir {
                    s.local_history.truncate(s.local_history_idx + 1);
                    s.local_history.push(target_dir.clone());
                    s.local_history_idx = s.local_history.len().saturating_sub(1);
                    s.local_dir = target_dir.clone();
                    let disp = target_dir.display().to_string();
                    let inp = s.local_path_input.clone();
                    inp.update(cx, |i, cx| i.set_value(disp, cx));
                }
                s.local_entries = list_local_dir(&s.local_dir);
                s.selected_local_set.clear();
                for (src, dst) in &moved {
                    s.undo_stack.push(SftpUndoEntry::RenameLocal {
                        old_path: src.clone(),
                        new_path: dst.clone(),
                    });
                    s.selected_local_set.insert(dst.clone());
                    s.selected_local = Some(dst.clone());
                }
            }
            let msg = format!("已移动 {} 个项目到 {}", moved.len(), target_dir.display());
            let undo = if moved.len() == 1 {
                SftpUndoEntry::RenameLocal {
                    old_path: moved[0].0.clone(),
                    new_path: moved[0].1.clone(),
                }
            } else {
                SftpUndoEntry::Batch(
                    moved
                        .iter()
                        .map(|(s, d)| SftpUndoEntry::RenameLocal {
                            old_path: s.clone(),
                            new_path: d.clone(),
                        })
                        .collect(),
                )
            };
            self.sftp_record_op_with_undo(tab_id, "本地移动", msg.clone(), true, Some(undo));
            self.push_toast(ToastLevel::Success, "本地移动完成", msg, cx);
        }
        if let Some(e) = first_err {
            self.push_toast(ToastLevel::Error, "本地移动失败", e, cx);
        }
        cx.notify();
    }

    pub(crate) fn sftp_copy_local_items(
        &mut self,
        tab_id: usize,
        target_dir: PathBuf,
        items: Vec<(PathBuf, String)>,
        cx: &mut Context<Self>,
    ) {
        let mut copied: Vec<PathBuf> = Vec::new();
        let mut first_err: Option<String> = None;
        for (src, name) in items {
            let mut dst = target_dir.join(&name);
            if src == dst {
                let mut cand = make_copy_path(&dst.display().to_string(), false);
                while PathBuf::from(&cand).exists() {
                    cand = make_copy_path(&cand, false);
                }
                dst = PathBuf::from(cand);
            }
            if src == target_dir {
                continue;
            }
            match copy_local_recursive(&src, &dst) {
                Ok(()) => copied.push(dst),
                Err(e) => {
                    self.sftp_record_op(
                        tab_id,
                        "本地复制",
                        format!("{} -> {} ({e})", src.display(), dst.display()),
                        false,
                    );
                    if first_err.is_none() {
                        first_err = Some(format!("{name}: {e}"));
                    }
                }
            }
        }
        if !copied.is_empty() {
            if let Some(s) = self.sftp_state_mut(tab_id) {
                s.local_entries = list_local_dir(&s.local_dir);
                s.selected_local_set.clear();
                for d in &copied {
                    s.selected_local_set.insert(d.clone());
                    s.selected_local = Some(d.clone());
                }
            }
            let msg = format!("已复制 {} 个项目到 {}", copied.len(), target_dir.display());
            self.sftp_record_op(tab_id, "本地复制", msg.clone(), true);
            self.push_toast(ToastLevel::Success, "本地复制完成", msg, cx);
        }
        if let Some(e) = first_err {
            self.push_toast(ToastLevel::Error, "本地复制失败", e, cx);
        }
        cx.notify();
    }

    pub(crate) fn sftp_copy_remote_items(
        &mut self,
        tab_id: usize,
        target_dir: String,
        items: Vec<(String, String)>,
        cx: &mut Context<Self>,
    ) {
        if items.is_empty() {
            return;
        }
        let Some(Some(host_id)) = self.sftp_state(tab_id).map(|s| s.host_id.clone()) else {
            return;
        };
        let Some(host) = self.ssh_hosts.iter().find(|h| h.id == host_id).cloned() else {
            return;
        };
        let base = target_dir.trim_end_matches('/');
        let pairs: Vec<(String, String)> = items
            .into_iter()
            .filter_map(|(src, name)| {
                let mut dst = if base.is_empty() {
                    format!("/{name}")
                } else {
                    format!("{base}/{name}")
                };
                if src == target_dir {
                    return None;
                }
                if src == dst {
                    dst = make_copy_path(&dst, true);
                }
                Some((src, dst))
            })
            .collect();
        if pairs.is_empty() {
            return;
        }
        if let Some(s) = self.sftp_state_mut(tab_id) {
            s.remote_loading = true;
        }
        cx.notify();
        let td = target_dir.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let mut copied = Vec::new();
                    let mut errs = Vec::new();
                    for (src, dst) in pairs {
                        match sftp_read_file(&host, &src)
                            .and_then(|data| sftp_write_file(&host, &dst, &data))
                        {
                            Ok(()) => copied.push((src, dst)),
                            Err(e) => errs.push(format!("{src}: {e:#}")),
                        }
                    }
                    (copied, errs)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let (copied, errs) = res;
                if let Some(s) = this.sftp_state_mut(tab_id) {
                    s.remote_loading = false;
                }
                if !copied.is_empty() {
                    let msg = format!("已复制 {} 个远程项目到 {td}", copied.len());
                    this.sftp_record_op(tab_id, "远程复制", msg.clone(), true);
                    this.push_toast(ToastLevel::Success, "复制完成", msg, cx);
                }
                if let Some(first_err) = errs.first() {
                    this.sftp_record_op(tab_id, "远程复制", first_err.clone(), false);
                    this.push_toast(ToastLevel::Error, "复制失败", first_err.clone(), cx);
                }
                this.sftp_refresh_remote(tab_id, cx);
            });
        })
        .detach();
    }

    pub(crate) fn sftp_start_sync(&mut self, tab_id: usize, cx: &mut Context<Self>) {
        let Some(state) = self.sftp_state(tab_id) else {
            return;
        };
        let direction = state.sync_direction;
        let exclude_raw = state.sync_exclude_input.read(cx).value().to_string();
        let rules: Vec<String> = exclude_raw
            .split([',', '，'])
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let local_dir = state.local_dir.clone();
        let remote_dir = state.remote_dir.clone();
        let base_r = remote_dir.trim_end_matches('/');

        let remote_names: std::collections::HashSet<String> = state
            .remote_entries
            .iter()
            .map(|e| e.name.clone())
            .collect();
        let local_names: std::collections::HashSet<String> = state
            .local_entries
            .iter()
            .map(|e| e.name.clone())
            .collect();

        let to_upload: Vec<PendingTransferItem> = if direction == 0 || direction == 2 {
            state
                .local_entries
                .iter()
                .filter(|e| {
                    !e.is_dir
                        && !matches_exclude_rules(&e.name, &rules)
                        && (direction == 0 || !remote_names.contains(&e.name))
                })
                .map(|e| PendingTransferItem {
                    name: e.name.clone(),
                    src_path: e.path.display().to_string(),
                    dst_path: if base_r.is_empty() {
                        format!("/{}", e.name)
                    } else {
                        format!("{base_r}/{}", e.name)
                    },
                    total_bytes: e.size,
                })
                .collect()
        } else {
            Vec::new()
        };

        let to_download: Vec<PendingTransferItem> = if direction == 1 || direction == 2 {
            state
                .remote_entries
                .iter()
                .filter(|e| {
                    !e.is_dir
                        && !matches_exclude_rules(&e.name, &rules)
                        && (direction == 1 || !local_names.contains(&e.name))
                })
                .map(|e| PendingTransferItem {
                    name: e.name.clone(),
                    src_path: e.path.clone(),
                    dst_path: local_dir.join(&e.name).display().to_string(),
                    total_bytes: e.size,
                })
                .collect()
        } else {
            Vec::new()
        };

        if to_upload.is_empty() && to_download.is_empty() {
            self.push_toast(
                ToastLevel::Info,
                "目录已同步",
                "没有需要同步的文件（或均已被排除规则过滤）",
                cx,
            );
            return;
        }

        let dir_label = match direction {
            0 => "本地 -> 远程",
            1 => "远程 -> 本地",
            _ => "双向同步",
        };
        self.sftp_record_op(
            tab_id,
            "目录同步",
            format!(
                "{dir_label}: 上传 {} 项, 下载 {} 项",
                to_upload.len(),
                to_download.len()
            ),
            true,
        );

        if !to_upload.is_empty() {
            self.sftp_queue_transfers(
                tab_id,
                SftpTransferDirection::Upload,
                remote_dir,
                to_upload,
                cx,
            );
        }
        if !to_download.is_empty() {
            self.sftp_queue_transfers(
                tab_id,
                SftpTransferDirection::Download,
                local_dir.display().to_string(),
                to_download,
                cx,
            );
        }
    }
}
