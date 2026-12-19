use downloader::progress::IProgress;
use downloader::protocols::{JoinInfo, StoreFile, Version};
use downloader::store::{
    equal_sha1, glob_match, local_matches, normalize_rel, rel_to_path, sha1_of_bytes, sha1_of_file,
};
use downloader::stream::bitstream::hex_encode;
use downloader::stream::filelist::{
    FileHeaderInfo, FileListReceiver, ReceivedFile, peek_file_header,
};
use downloader::stream::transport::{MessageProgress, Reliability, Transport};
use downloader::text::{escape_for_log, json_string, to_utf8_lossy};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static STOP: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
extern "C" fn on_signal(_sig: libc::c_int) {
    STOP.store(true, Ordering::SeqCst);
}

#[cfg(unix)]
fn install_signals() {
    unsafe {
        libc::signal(libc::SIGINT, on_signal as *const () as usize);
        libc::signal(libc::SIGTERM, on_signal as *const () as usize);
    }
}

#[cfg(not(unix))]
fn install_signals() {}

#[derive(Clone)]
struct Options {
    host: String,
    port: u16,
    name: String,
    password: String,
    out_dir: String,
    manifest: String,
    jsonl: String,
    log_file: String,
    only: Vec<String>,
    timeout_sec: f64,
    force: bool,
    list_files: bool,
    verbose: bool,
    progress_json: bool,
    progress_interval: f64,
    version: Version,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 8192,
            name: "vcmpbot".to_string(),
            password: String::new(),
            out_dir: String::new(),
            manifest: String::new(),
            jsonl: String::new(),
            log_file: String::new(),
            only: Vec::new(),
            timeout_sec: 300.0,
            force: false,
            list_files: false,
            verbose: false,
            progress_json: false,
            progress_interval: 0.5,
            version: Version::V0471,
        }
    }
}

struct Output {
    log: Option<File>,
    jsonl: Option<File>,
}

impl Output {
    fn new(opt: &Options) -> Self {
        let mut log = None;
        if !opt.log_file.is_empty() {
            match OpenOptions::new()
                .create(true)
                .append(true)
                .open(&opt.log_file)
            {
                Ok(f) => log = Some(f),
                Err(_) => eprintln!("downloader: cannot open log file"),
            }
        }
        let mut jsonl = None;
        if !opt.jsonl.is_empty() {
            match OpenOptions::new()
                .create(true)
                .append(true)
                .open(&opt.jsonl)
            {
                Ok(f) => jsonl = Some(f),
                Err(_) => eprintln!("downloader: cannot open jsonl file"),
            }
        }
        Self { log, jsonl }
    }

    fn line(&mut self, s: &str) {
        println!("{}", s);
        let _ = std::io::stdout().flush();
        if let Some(f) = self.log.as_mut() {
            let _ = writeln!(f, "{}", s);
            let _ = f.flush();
        }
    }

    fn json(&mut self, s: &str) {
        if let Some(f) = self.jsonl.as_mut() {
            let _ = writeln!(f, "{}", s);
            let _ = f.flush();
        }
    }

    fn stdout_json(&mut self, s: &str) {
        println!("{}", s);
        let _ = std::io::stdout().flush();
    }

    fn progress(&mut self, s: &str, to_stdout: bool) {
        self.json(s);
        if to_stdout {
            self.stdout_json(s);
        }
    }
}

fn epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn append_part(path: &std::path::Path) -> PathBuf {
    let mut os = path.to_path_buf().into_os_string();
    os.push(".part");
    PathBuf::from(os)
}

struct ActiveFileProgress {
    bytes_done: u64,
    bytes_total: u64,
    last_emit: Instant,
    last_percent: f64,
}

fn progress_percent(done: u64, total: u64) -> f64 {
    if total == 0 {
        100.0
    } else {
        ((done as f64) * 10000.0 / (total as f64)).round() / 100.0
    }
}

struct Session<'a> {
    opt: &'a Options,
    out: &'a mut Output,
    transport: Transport,
    receiver: FileListReceiver,
    join: JoinInfo,
    expected: BTreeMap<Vec<u8>, StoreFile>,
    pending: Vec<StoreFile>,
    selected: Vec<StoreFile>,
    pending_pos: usize,
    batch_requested: usize,
    batch_received: usize,
    files_skipped: usize,
    files_done: usize,
    files_failed: usize,
    connected: bool,
    joined: bool,
    join_retries: u32,
    last_join_send: Instant,
    finished: bool,
    finish_at: Instant,
    result: i32,
    start: Instant,
    files_total: usize,
    selected_bytes_total: Option<u64>,
    progress_files_done: usize,
    progress_bytes_done: u64,
    active_files: BTreeMap<Vec<u8>, ActiveFileProgress>,
    progress_keys: BTreeMap<u64, Option<FileHeaderInfo>>,
    last_overall_progress: Instant,
    last_overall_bytes_done: u64,
    last_overall_files_done: usize,
}

impl<'a> Session<'a> {
    fn new(opt: &'a Options, out: &'a mut Output) -> Result<Self, String> {
        let transport =
            Transport::connect(opt.version, &opt.host, opt.port, opt.password.as_bytes())?;
        let now = Instant::now();
        Ok(Self {
            opt,
            out,
            transport,
            receiver: FileListReceiver::new(),
            join: JoinInfo::default(),
            expected: BTreeMap::new(),
            pending: Vec::new(),
            selected: Vec::new(),
            pending_pos: 0,
            batch_requested: 0,
            batch_received: 0,
            files_skipped: 0,
            files_done: 0,
            files_failed: 0,
            connected: false,
            joined: false,
            join_retries: 0,
            last_join_send: now,
            finished: false,
            finish_at: now,
            result: 0,
            start: now,
            files_total: 0,
            selected_bytes_total: None,
            progress_files_done: 0,
            progress_bytes_done: 0,
            active_files: BTreeMap::new(),
            progress_keys: BTreeMap::new(),
            last_overall_progress: now - Duration::from_secs(10),
            last_overall_bytes_done: 0,
            last_overall_files_done: 0,
        })
    }

    fn send_join_packet(&mut self) {
        match self.opt.version.build_join(self.opt.name.as_bytes()) {
            Ok(payload) => {
                if let Err(e) = self
                    .transport
                    .send_message(payload, Reliability::Reliable, 0)
                {
                    let line = format!("[error] join: {}", e);
                    self.out.line(&line);
                }
                self.last_join_send = Instant::now();
            }
            Err(e) => {
                let line = format!("[error] join: {}", e);
                self.out.line(&line);
            }
        }
    }

    fn send_store_request(&mut self, list: &[StoreFile]) {
        let payload = self.opt.version.build_store_request(list);
        if let Err(e) = self
            .transport
            .send_message(payload, Reliability::ReliableOrdered, 0)
        {
            let line = format!("[error] store request: {}", e);
            self.out.line(&line);
        }
    }

    fn send_batch(&mut self) {
        self.batch_requested = 0;
        self.batch_received = 0;
        if self.pending_pos >= self.pending.len() {
            self.finished = true;
            self.finish_at = Instant::now() + Duration::from_millis(300);
            return;
        }
        let take = std::cmp::min(255, self.pending.len() - self.pending_pos);
        let batch = self.pending[self.pending_pos..self.pending_pos + take].to_vec();
        self.pending_pos += take;
        self.batch_requested = take;
        self.receiver.start_batch();
        self.send_store_request(&batch);
        let line = format!(
            "[store] requesting {} file(s) ({}/{})",
            take,
            self.pending_pos,
            self.pending.len()
        );
        self.out.line(&line);
    }

    fn maybe_batch_done(&mut self) {
        if self.receiver.done {
            self.receiver.done = false;
            self.after_batch_done();
        }
    }

    fn after_batch_done(&mut self) {
        let received = self.batch_received;
        if received != self.batch_requested {
            let line = format!(
                "[store] batch: {}/{} delivered (verifying duplicates/missing)",
                received, self.batch_requested
            );
            self.out.line(&line);
        }
        if self.pending_pos < self.pending.len() && !STOP.load(Ordering::SeqCst) {
            self.send_batch();
        } else {
            self.finalize_download();
        }
    }

    fn write_downloaded_file(&mut self, f: &StoreFile, data: &[u8]) -> bool {
        let local = PathBuf::from(&self.opt.out_dir).join(rel_to_path(&f.name));
        if let Some(parent) = local.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let part = append_part(&local);
        let mut file = match File::create(&part) {
            Ok(f) => f,
            Err(_) => {
                let line = format!("[error] cannot write {}", part.to_string_lossy());
                self.out.line(&line);
                return false;
            }
        };
        if file.write_all(data).is_err() || file.flush().is_err() {
            let line = format!("[error] write failed {}", part.to_string_lossy());
            self.out.line(&line);
            return false;
        }
        drop(file);
        let _ = fs::remove_file(&local);
        if let Err(e) = fs::rename(&part, &local) {
            let line = format!("[error] rename failed {}: {}", local.to_string_lossy(), e);
            self.out.line(&line);
            return false;
        }
        true
    }

    fn update_file_progress(&mut self, name: Vec<u8>, bytes_done: u64, bytes_total: u64) {
        let now = Instant::now();
        let interval_secs = if self.opt.progress_interval > 0.0 {
            self.opt.progress_interval
        } else {
            0.05
        };
        let interval = Duration::from_secs_f64(interval_secs);
        let percent = progress_percent(bytes_done, bytes_total);
        let emit;
        if let Some(entry) = self.active_files.get_mut(&name) {
            entry.bytes_done = bytes_done;
            entry.bytes_total = bytes_total;
            if now.duration_since(entry.last_emit) >= interval
                || (percent - entry.last_percent).abs() >= 1.0
            {
                entry.last_emit = now;
                entry.last_percent = percent;
                emit = true;
            } else {
                emit = false;
            }
        } else {
            self.active_files.insert(
                name.clone(),
                ActiveFileProgress {
                    bytes_done,
                    bytes_total,
                    last_emit: now,
                    last_percent: percent,
                },
            );
            emit = true;
        }
        if emit {
            self.emit_file_progress_json(&name, bytes_done, bytes_total);
        }
    }

    fn emit_file_progress_json(&mut self, name: &[u8], bytes_done: u64, bytes_total: u64) {
        let percent = progress_percent(bytes_done, bytes_total);
        let json = format!(
            "{{\"ts\":{},\"type\":\"progress\",\"scope\":\"file\",\"file\":{},\"bytes_done\":{},\"bytes_total\":{},\"percent\":{:.2}}}",
            epoch_ms(),
            json_string(name),
            bytes_done,
            bytes_total,
            percent
        );
        let to_stdout = self.opt.progress_json;
        self.out.progress(&json, to_stdout);
    }

    fn emit_overall_progress(&mut self, force: bool) {
        if self.opt.list_files || self.files_total == 0 {
            return;
        }
        let now = Instant::now();
        let interval_secs = if self.opt.progress_interval > 0.0 {
            self.opt.progress_interval
        } else {
            0.05
        };
        let active_bytes: u64 = self.active_files.values().map(|a| a.bytes_done).sum();
        let bytes_done = self.progress_bytes_done.saturating_add(active_bytes);
        let changed = bytes_done != self.last_overall_bytes_done
            || self.progress_files_done != self.last_overall_files_done;
        if !force
            && (!changed
                || now.duration_since(self.last_overall_progress).as_secs_f64() < interval_secs)
        {
            return;
        }
        self.last_overall_progress = now;
        self.last_overall_bytes_done = bytes_done;
        self.last_overall_files_done = self.progress_files_done;
        let bytes_total = self.selected_bytes_total;
        let percent = match bytes_total {
            Some(total) => progress_percent(bytes_done, total),
            None => {
                if self.files_total == 0 {
                    0.0
                } else {
                    let active_fraction: f64 = self
                        .active_files
                        .values()
                        .map(|a| {
                            if a.bytes_total > 0 {
                                (a.bytes_done as f64 / a.bytes_total as f64).min(1.0)
                            } else {
                                0.0
                            }
                        })
                        .sum();
                    let done_units = self.progress_files_done as f64 + active_fraction;
                    ((done_units * 10000.0 / (self.files_total as f64))
                        .clamp(0.0, 10000.0)
                        .round())
                        / 100.0
                }
            }
        };
        let bytes_total_json = match bytes_total {
            Some(v) => v.to_string(),
            None => "null".to_string(),
        };
        let json = format!(
            "{{\"ts\":{},\"type\":\"progress\",\"scope\":\"overall\",\"files_done\":{},\"files_total\":{},\"bytes_done\":{},\"bytes_total\":{},\"percent\":{:.2}}}",
            epoch_ms(),
            self.progress_files_done,
            self.files_total,
            bytes_done,
            bytes_total_json,
            percent
        );
        let to_stdout = self.opt.progress_json;
        self.out.progress(&json, to_stdout);
    }

    fn handle_file_progress(&mut self, mp: MessageProgress) {
        if self.opt.list_files {
            return;
        }
        let key = if mp.reliability == 3 {
            ((mp.ordering_channel as u64) << 32) | (mp.ordering_index as u64)
        } else {
            (1u64 << 63) | (mp.split_id as u64)
        };
        let header: Option<FileHeaderInfo>;
        if let Some(existing) = self.progress_keys.get(&key) {
            match existing {
                Some(info) => header = Some(info.clone()),
                None => return,
            }
        } else if let Some(first) = &mp.first_fragment {
            if first.is_empty() || first[0] != self.opt.version.ids().file_list_file {
                self.progress_keys.insert(key, None);
                return;
            }
            match peek_file_header(first) {
                Some(info) => {
                    self.progress_keys.insert(key, Some(info.clone()));
                    header = Some(info);
                }
                None => {
                    self.progress_keys.insert(key, None);
                    return;
                }
            }
        } else {
            return;
        }
        if let Some(info) = header {
            let done = mp
                .bytes_received
                .saturating_sub(info.header_bytes)
                .min(info.file_len);
            self.update_file_progress(info.name, done, info.file_len);
        }
    }

    fn on_file(&mut self, file: ReceivedFile) {
        let raw_name = file.name.clone();
        let rel = match normalize_rel(&raw_name) {
            Some(r) => r,
            None => {
                self.files_failed += 1;
                let line = format!(
                    "[error] server sent unsafe file path {}",
                    escape_for_log(&to_utf8_lossy(&raw_name))
                );
                self.out.line(&line);
                return;
            }
        };
        let expected = self.expected.get(&rel).cloned();
        let len = file.data.len();
        let mut hash_ok = false;
        if let Some(exp) = &expected {
            let digest = sha1_of_bytes(&file.data);
            if equal_sha1(&digest, &exp.sha1) && (!exp.has_size || len == exp.size as usize) {
                hash_ok = true;
            }
        }
        if !hash_ok {
            self.files_failed += 1;
            let line = format!(
                "[error] file {} failed size/sha1 verification (got {} bytes)",
                escape_for_log(&to_utf8_lossy(&rel)),
                len
            );
            self.out.line(&line);
            let json = format!(
                "{{\"ts\":{},\"type\":\"file_error\",\"file\":{},\"size\":{}}}",
                epoch_ms(),
                json_string(&rel),
                len
            );
            self.out.json(&json);
            return;
        }
        let exp = expected.unwrap();
        if !self.write_downloaded_file(&exp, &file.data) {
            self.files_failed += 1;
            return;
        }
        self.files_done += 1;
        self.batch_received += 1;
        self.increase_current_file_count();
        self.increase_current_bytes(len);
        self.active_files.remove(&rel);
        self.emit_file_progress_json(&rel, len as u64, len as u64);
        let line = format!(
            "[file] {} {} bytes sha1=OK ({}/{})",
            escape_for_log(&to_utf8_lossy(&rel)),
            len,
            self.batch_received,
            self.batch_requested
        );
        self.out.line(&line);
        let json = format!(
            "{{\"ts\":{},\"type\":\"file\",\"file\":{},\"size\":{},\"status\":\"ok\"}}",
            epoch_ms(),
            json_string(&rel),
            len
        );
        self.out.json(&json);
        self.emit_overall_progress(true);
    }

    fn prepare_download(&mut self) {
        self.pending.clear();
        self.selected.clear();
        self.pending_pos = 0;
        self.batch_requested = 0;
        self.batch_received = 0;
        self.files_done = 0;
        self.files_skipped = 0;
        self.files_failed = 0;
        self.set_current_file_count(0);
        self.set_current_bytes(0);
        self.active_files.clear();
        self.progress_keys.clear();
        self.last_overall_bytes_done = 0;
        self.last_overall_files_done = 0;
        let join_files = self.join.files.clone();
        for f in join_files {
            let rel = match normalize_rel(&f.name) {
                Some(r) => r,
                None => {
                    self.files_failed += 1;
                    continue;
                }
            };
            if !self.opt.only.is_empty() {
                let matched = self
                    .opt
                    .only
                    .iter()
                    .any(|pat| glob_match(pat.as_bytes(), &rel));
                if !matched {
                    continue;
                }
            }
            let mut sel = f.clone();
            sel.name = rel.clone();
            self.selected.push(sel);
            let local = PathBuf::from(&self.opt.out_dir).join(rel_to_path(&rel));
            let mut need = true;
            if !self.opt.force
                && local.is_file()
                && let Some((digest, size)) = sha1_of_file(&local)
                && equal_sha1(&digest, &f.sha1)
                && (!f.has_size || size == f.size as u64)
            {
                need = false;
            }
            if need {
                let mut copy = f.clone();
                copy.name = rel;
                self.pending.push(copy);
            } else {
                self.files_skipped += 1;
                self.increase_current_file_count();
                if let Ok(md) = fs::metadata(&local) {
                    self.increase_current_bytes(md.len() as usize);
                }
                let line = format!(
                    "[skip] {} (sha1 matches)",
                    escape_for_log(&to_utf8_lossy(&rel))
                );
                self.out.line(&line);
                let json = format!(
                    "{{\"ts\":{},\"type\":\"skip\",\"file\":{}}}",
                    epoch_ms(),
                    json_string(&rel)
                );
                self.out.json(&json);
            }
        }
        self.set_max_file_counts(self.selected.len());
        if !self.selected.is_empty() && self.selected.iter().all(|f| f.has_size) {
            let total: u64 = self.selected.iter().map(|f| f.size as u64).sum();
            self.set_max_bytes(total as usize);
        } else {
            self.selected_bytes_total = None;
        }
        if self.pending.is_empty() {
            let line = format!(
                "[download] nothing to download ({} file(s) already up to date)",
                self.files_skipped
            );
            self.out.line(&line);
        }
        self.emit_overall_progress(true);
    }

    fn fill_duplicate(&mut self, f: &StoreFile) -> bool {
        let candidates: Vec<StoreFile> = self
            .expected
            .values()
            .filter(|src| {
                src.name != f.name
                    && equal_sha1(&src.sha1, &f.sha1)
                    && local_matches(&self.opt.out_dir, src)
            })
            .cloned()
            .collect();
        for src in candidates {
            let src_path = PathBuf::from(&self.opt.out_dir).join(rel_to_path(&src.name));
            let dst_path = PathBuf::from(&self.opt.out_dir).join(rel_to_path(&f.name));
            if let Some(parent) = dst_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let part = append_part(&dst_path);
            let _ = fs::remove_file(&part);
            if fs::copy(&src_path, &part).is_err() {
                continue;
            }
            let mut part_size = 0u64;
            let ok = match sha1_of_file(&part) {
                Some((digest, size)) => {
                    part_size = size;
                    equal_sha1(&digest, &f.sha1) && (!f.has_size || size == f.size as u64)
                }
                None => false,
            };
            if !ok {
                let _ = fs::remove_file(&part);
                continue;
            }
            let _ = fs::remove_file(&dst_path);
            if fs::rename(&part, &dst_path).is_err() {
                continue;
            }
            let line = format!(
                "[dup] {} <- {} (same sha1)",
                escape_for_log(&to_utf8_lossy(&f.name)),
                escape_for_log(&to_utf8_lossy(&src.name))
            );
            self.out.line(&line);
            let json = format!(
                "{{\"ts\":{},\"type\":\"dup\",\"file\":{},\"source\":{}}}",
                epoch_ms(),
                json_string(&f.name),
                json_string(&src.name)
            );
            self.out.json(&json);
            self.increase_current_file_count();
            self.increase_current_bytes(part_size as usize);
            self.active_files.remove(&f.name);
            self.emit_file_progress_json(&f.name, part_size, part_size);
            return true;
        }
        false
    }

    fn finalize_download(&mut self) {
        let mut verified = 0usize;
        let mut filled = 0usize;
        let mut failed = 0usize;
        let mut verified_bytes = 0u64;
        let selected = self.selected.clone();
        for f in &selected {
            if local_matches(&self.opt.out_dir, f) {
                verified += 1;
                let path = PathBuf::from(&self.opt.out_dir).join(rel_to_path(&f.name));
                verified_bytes = verified_bytes
                    .saturating_add(fs::metadata(&path).map(|m| m.len()).unwrap_or(0));
                continue;
            }
            if self.fill_duplicate(f) {
                verified += 1;
                filled += 1;
                let path = PathBuf::from(&self.opt.out_dir).join(rel_to_path(&f.name));
                verified_bytes = verified_bytes
                    .saturating_add(fs::metadata(&path).map(|m| m.len()).unwrap_or(0));
                continue;
            }
            failed += 1;
            let line = format!(
                "[error] missing or unverified: {}",
                escape_for_log(&to_utf8_lossy(&f.name))
            );
            self.out.line(&line);
            let json = format!(
                "{{\"ts\":{},\"type\":\"file_error\",\"file\":{}}}",
                epoch_ms(),
                json_string(&f.name)
            );
            self.out.json(&json);
        }
        self.files_done = verified;
        self.files_failed = failed;
        self.set_current_file_count(verified);
        self.set_current_bytes(verified_bytes as usize);
        self.active_files.clear();
        let line = format!(
            "[download] done: {}/{} verified, {} skipped at start, {} filled from duplicate sha1, {} failed",
            verified,
            selected.len(),
            self.files_skipped,
            filled,
            failed
        );
        self.out.line(&line);
        let json = format!(
            "{{\"ts\":{},\"type\":\"download_done\",\"ok\":{},\"total\":{},\"skipped\":{},\"filled\":{},\"failed\":{}}}",
            epoch_ms(),
            verified,
            selected.len(),
            self.files_skipped,
            filled,
            failed
        );
        self.out.json(&json);
        self.emit_overall_progress(true);
        self.finished = true;
        self.finish_at = Instant::now() + Duration::from_millis(300);
    }

    fn handle_join(&mut self, msg: &[u8]) {
        let info = match self.opt.version.parse_join(msg) {
            Ok(i) => i,
            Err(e) => {
                let line = format!("[error] {}", e);
                self.out.line(&line);
                self.finished = true;
                self.finish_at = Instant::now();
                return;
            }
        };
        self.expected.clear();
        for f in &info.files {
            match normalize_rel(&f.name) {
                Some(rel) => {
                    let mut copy = f.clone();
                    copy.name = rel.clone();
                    self.expected.insert(rel, copy);
                }
                None => {
                    let line = format!(
                        "[warn] refusing unsafe store path {}",
                        escape_for_log(&to_utf8_lossy(&f.name))
                    );
                    self.out.line(&line);
                }
            }
        }
        let storeurl_display = if info.has_store_url {
            to_utf8_lossy(&info.store_url)
        } else {
            "(none)".to_string()
        };
        let host_display = escape_for_log(&to_utf8_lossy(&info.hostname));
        let self_display = escape_for_log(&to_utf8_lossy(&info.name));
        let line = format!(
            "[join] pid={} host=\"{}\" self=\"{}\" files={} storeurl={}",
            info.player_id,
            host_display,
            self_display,
            info.files.len(),
            storeurl_display
        );
        self.out.line(&line);
        let json = format!(
            "{{\"ts\":{},\"type\":\"join\",\"pid\":{},\"host\":{},\"name\":{},\"files\":{},\"storeurl\":{}}}",
            epoch_ms(),
            info.player_id,
            json_string(&info.hostname),
            json_string(&info.name),
            info.files.len(),
            json_string(&info.store_url)
        );
        self.out.json(&json);
        if self.opt.list_files {
            for f in &info.files {
                let sha = hex_encode(&f.sha1);
                let name = escape_for_log(&to_utf8_lossy(&f.name));
                let l = if f.has_size {
                    format!("  {:>10}  {}  {}", f.size, sha, name)
                } else {
                    format!("           ?  {}  {}", sha, name)
                };
                self.out.line(&l);
            }
        }
        if !self.opt.manifest.is_empty() {
            self.write_manifest(&info);
        }
        self.join = info;
        self.joined = true;
        if !self.opt.list_files {
            self.prepare_download();
            if self.pending.is_empty() {
                self.send_store_request(&[]);
                self.finalize_download();
            } else {
                self.send_batch();
            }
        } else {
            self.send_store_request(&[]);
            self.finished = true;
            self.finish_at = Instant::now() + Duration::from_millis(500);
        }
    }

    fn write_manifest(&mut self, info: &JoinInfo) {
        let mut out = String::new();
        let server = format!("{}:{}", self.opt.host, self.opt.port);
        out.push_str("{\n");
        out.push_str(&format!(
            "  \"server\": {},\n",
            json_string(server.as_bytes())
        ));
        out.push_str(&format!(
            "  \"hostname\": {},\n",
            json_string(&info.hostname)
        ));
        out.push_str(&format!(
            "  \"storeurl\": {},\n",
            json_string(&info.store_url)
        ));
        out.push_str("  \"files\": [\n");
        for (i, f) in info.files.iter().enumerate() {
            let size = if f.has_size {
                f.size.to_string()
            } else {
                "null".to_string()
            };
            out.push_str(&format!(
                "    {{\"name\": {}, \"size\": {}, \"sha1\": \"{}\"}}{}\n",
                json_string(&f.name),
                size,
                hex_encode(&f.sha1),
                if i + 1 < info.files.len() { "," } else { "" }
            ));
        }
        out.push_str("  ]\n}\n");
        match File::create(&self.opt.manifest) {
            Ok(mut f) => {
                if f.write_all(out.as_bytes()).is_ok() {
                    let line = format!("[manifest] wrote {}", self.opt.manifest);
                    self.out.line(&line);
                }
            }
            Err(_) => {
                let line = format!("[warn] cannot open manifest {}", self.opt.manifest);
                self.out.line(&line);
            }
        }
    }

    fn handle_message(&mut self, msg: Vec<u8>) {
        if msg.is_empty() {
            return;
        }
        let ids = self.opt.version.ids();
        let id = msg[0];
        if id == ids.connection_accepted {
            self.connected = true;
            let line = format!("[connect] accepted by {}:{}", self.opt.host, self.opt.port);
            self.out.line(&line);
            self.send_join_packet();
        } else if id == ids.connection_attempt_failed {
            self.out.line("[error] connection attempt failed");
            self.result = 1;
            self.finished = true;
            self.finish_at = Instant::now();
        } else if id == ids.no_free_incoming {
            self.out.line("[error] server is full");
            self.result = 1;
            self.finished = true;
            self.finish_at = Instant::now();
        } else if id == ids.invalid_password {
            self.out.line("[error] wrong server password");
            self.result = 1;
            self.finished = true;
            self.finish_at = Instant::now();
        } else if id == ids.incompatible_protocol {
            let server_ver = msg.get(1).copied().unwrap_or(0);
            let line = format!(
                "[error] incompatible SLikeNet protocol version (server={})",
                server_ver
            );
            self.out.line(&line);
            self.result = 1;
            self.finished = true;
            self.finish_at = Instant::now();
        } else if id == ids.disconnection_notification || id == ids.connection_lost {
            let reason = if id == ids.connection_lost {
                "connection lost"
            } else {
                "disconnected by server"
            };
            let line = format!("[disconnect] {}", reason);
            self.out.line(&line);
            self.result = 1;
            self.finished = true;
            self.finish_at = Instant::now();
        } else if id == ids.ip_recently_connected {
            self.out
                .line("[warn] server says this IP connected recently, retrying...");
        } else if id == ids.join {
            self.handle_join(&msg);
        } else if id == ids.file_list_header {
            let _ = self.receiver.handle_header(&msg);
            self.maybe_batch_done();
        } else if id == ids.file_list_file {
            if let Some(file) = self.receiver.handle_file(&msg) {
                self.on_file(file);
            }
            self.maybe_batch_done();
        } else if id == ids.file_list_reference_push {
            if let Some(res) = self.receiver.handle_reference_push(&msg) {
                let ack = vec![
                    ids.file_list_reference_push_ack,
                    (res.set_id >> 8) as u8,
                    (res.set_id & 0xFF) as u8,
                ];
                let _ = self.transport.send_message(ack, Reliability::Reliable, 0);
                if let Some(file) = res.completed {
                    self.on_file(file);
                } else if let Some((name, done, total)) = res.progress {
                    self.update_file_progress(name, done, total);
                }
                self.maybe_batch_done();
            }
        } else if id == ids.file_list_reference_push_ack {
            // Not used by the receiving side.
        } else if self.opt.verbose {
            let line = format!("[packet] id=0x{:02X} len={}", id, msg.len());
            self.out.line(&line);
        }
    }

    fn run(&mut self) -> i32 {
        let line = format!(
            "[connect] joining {}:{} as {}",
            self.opt.host, self.opt.port, self.opt.name
        );
        self.out.line(&line);
        let mut result = 0;
        while !STOP.load(Ordering::SeqCst) {
            if let Some(err) = self.transport.handshake_error.take() {
                let line = format!("[error] {}", err);
                self.out.line(&line);
                result = 1;
                break;
            }
            let messages = self.transport.poll();
            for mp in self.transport.take_progress() {
                self.handle_file_progress(mp);
            }
            for msg in messages {
                self.handle_message(msg);
            }
            self.maybe_batch_done();
            if !self.opt.list_files && !self.finished {
                self.emit_overall_progress(false);
            }
            let now = Instant::now();
            if self.finished && self.result != 0 && now >= self.finish_at {
                result = self.result;
                break;
            }
            if !self.joined
                && self.connected
                && !self.finished
                && self.last_join_send.elapsed() >= Duration::from_secs(3)
                && self.join_retries < 3
            {
                self.join_retries += 1;
                let line = format!(
                    "[warn] no JOIN response, resending join ({}/3)",
                    self.join_retries
                );
                self.out.line(&line);
                self.send_join_packet();
            }
            if self.opt.timeout_sec > 0.0
                && !self.finished
                && self.start.elapsed().as_secs_f64() > self.opt.timeout_sec
            {
                let line = format!(
                    "[error] timed out after {:.0}s ({} ok, {} failed)",
                    self.opt.timeout_sec, self.files_done, self.files_failed
                );
                self.out.line(&line);
                result = 2;
                break;
            }
            if self.finished && now >= self.finish_at {
                result = self.result;
                break;
            }
            if !self.connected && !self.joined && self.start.elapsed().as_secs_f64() > 10.0 {
                self.out.line("[error] could not connect (timed out)");
                result = 1;
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        result
    }
}

impl<'a> IProgress for Session<'a> {
    fn set_max_file_counts(&mut self, count: usize) {
        self.files_total = count;
    }

    fn set_current_file_count(&mut self, count: usize) {
        self.progress_files_done = count;
    }

    fn increase_current_file_count(&mut self) {
        self.progress_files_done = self.progress_files_done.saturating_add(1);
    }

    fn decrease_current_file_count(&mut self) {
        self.progress_files_done = self.progress_files_done.saturating_sub(1);
    }

    fn set_max_bytes(&mut self, size: usize) {
        self.selected_bytes_total = Some(size as u64);
    }

    fn set_current_bytes(&mut self, size: usize) {
        self.progress_bytes_done = size as u64;
    }

    fn increase_current_bytes(&mut self, size: usize) {
        self.progress_bytes_done = self.progress_bytes_done.saturating_add(size as u64);
    }

    fn decrease_current_bytes(&mut self, size: usize) {
        self.progress_bytes_done = self.progress_bytes_done.saturating_sub(size as u64);
    }
}

fn usage_text(version: Version) -> String {
    format!(
        "downloader - VC:MP store resource downloader\n\
\n\
Usage:\n\
  downloader [download] SERVER[:PORT] --out DIR [options]\n\
  downloader [download] --host HOST[:PORT] --out DIR [options]\n\
\n\
Examples:\n\
  downloader download 144.217.243.82:2021 --out ./store\n\
  downloader download 144.217.243.82:2021 --target rel004 --out ./store\n\
  downloader --host 144.217.243.82 --port 2021 --out ./store\n\
\n\
Options:\n\
  SERVER[:PORT]       positional server address (port defaults to 8192)\n\
  --host H[:PORT]     server IPv4/hostname, port may be embedded (alias: --server, --address)\n\
  --port P            server UDP port (default 8192; overrides an embedded port)\n\
  --name NAME         player name used for the fake client (default vcmpbot)\n\
  --password PW       server password (if any)\n\
  --target VER        0471|0470|rel004|rel006 (default 0471)\n\
  --out DIR           download directory (required unless --list-files)\n\
  --only PATTERN      only download matching store paths (glob, repeatable)\n\
  --force             re-download files even if local SHA1 matches\n\
  --list-files        print the store file list received in JOIN\n\
  --manifest FILE     write the store file list as JSON\n\
  --jsonl FILE        append machine-readable events as JSON Lines\n\
  --log FILE          append human-readable output to FILE\n\
  --timeout SEC       overall download timeout (default 300, 0 = off)\n\
  --progress-json     print download progress as JSON Lines to stdout\n\
  --progress-interval SEC  seconds between progress updates (default 0.5)\n\
  --verbose           log every received packet id and file progress\n\
  -h, --help          show this help\n\
\n\
Protocol target: {}.\n",
        version.display_name()
    )
}

fn take_value(
    args: &[String],
    i: &mut usize,
    inline: Option<String>,
    key: &str,
) -> Result<String, i32> {
    if let Some(v) = inline {
        return Ok(v);
    }
    if *i + 1 < args.len() {
        *i += 1;
        return Ok(args[*i].clone());
    }
    eprintln!("downloader: {} requires a value", key);
    Err(64)
}

fn parse_host_port(value: &str) -> Result<(String, Option<u16>), String> {
    let v = value.trim();
    if v.is_empty() {
        return Err("empty server address".to_string());
    }
    if let Some(rest) = v.strip_prefix('[')
        && let Some(end) = rest.find(']')
    {
        let host = rest[..end].to_string();
        let tail = &rest[end + 1..];
        if tail.is_empty() {
            return Ok((format!("[{}]", host), None));
        }
        if let Some(port_str) = tail.strip_prefix(':') {
            let port = port_str
                .parse::<u16>()
                .map_err(|_| format!("invalid port in address '{}'", value))?;
            return Ok((host, Some(port)));
        }
        return Err(format!("invalid address '{}'", value));
    }
    if v.matches(':').count() == 1 {
        let (host, port_str) = v.rsplit_once(':').unwrap();
        if host.is_empty() {
            return Err(format!("invalid address '{}'", value));
        }
        let port = port_str
            .parse::<u16>()
            .map_err(|_| format!("invalid port in address '{}'", value))?;
        return Ok((host.to_string(), Some(port)));
    }
    if v.contains(':') {
        return Ok((v.to_string(), None));
    }
    Ok((v.to_string(), None))
}

fn apply_host_arg(opt: &mut Options, value: &str, port_explicit: bool) -> Result<(), i32> {
    match parse_host_port(value) {
        Ok((host, port)) => {
            opt.host = host;
            if !port_explicit && let Some(p) = port {
                opt.port = p;
            }
            Ok(())
        }
        Err(e) => {
            eprintln!("downloader: {}", e);
            Err(64)
        }
    }
}

fn parse_args() -> Result<Options, i32> {
    let args: Vec<String> = std::env::args().collect();
    let mut opt = Options::default();
    let mut i = 1usize;
    let mut port_explicit = false;
    let mut positional_addr: Option<String> = None;
    while i < args.len() {
        let arg = args[i].clone();
        if arg == "-h" || arg == "--help" {
            print!("{}", usage_text(opt.version));
            return Err(0);
        }
        if arg == "--version" {
            println!("downloader ({})", opt.version.display_name());
            return Err(0);
        }
        if arg == "download" {
            i += 1;
            continue;
        }
        if arg == "listen" {
            eprintln!(
                "downloader: listen mode is not supported; this tool only downloads store resources"
            );
            return Err(64);
        }
        if !arg.starts_with('-') {
            if positional_addr.is_none() {
                positional_addr = Some(arg);
                i += 1;
                continue;
            }
            eprintln!("downloader: unexpected argument {}", arg);
            return Err(64);
        }
        let (key, inline) = match arg.find('=') {
            Some(eq) => (arg[..eq].to_string(), Some(arg[eq + 1..].to_string())),
            None => (arg.clone(), None),
        };
        match key.as_str() {
            "--host" | "--server" | "--address" => {
                let v = take_value(&args, &mut i, inline, &key)?;
                apply_host_arg(&mut opt, &v, port_explicit)?;
            }
            "--name" => opt.name = take_value(&args, &mut i, inline, &key)?,
            "--password" => opt.password = take_value(&args, &mut i, inline, &key)?,
            "--out" => opt.out_dir = take_value(&args, &mut i, inline, &key)?,
            "--manifest" => opt.manifest = take_value(&args, &mut i, inline, &key)?,
            "--jsonl" => opt.jsonl = take_value(&args, &mut i, inline, &key)?,
            "--log" => opt.log_file = take_value(&args, &mut i, inline, &key)?,
            "--only" => opt.only.push(take_value(&args, &mut i, inline, &key)?),
            "--target" | "--protocol" => {
                let v = take_value(&args, &mut i, inline, &key)?;
                match Version::parse(&v) {
                    Some(ver) => opt.version = ver,
                    None => {
                        eprintln!("downloader: invalid value for {}: {}", key, v);
                        return Err(64);
                    }
                }
            }
            "--port" => {
                let v = take_value(&args, &mut i, inline, &key)?;
                match v.parse::<u16>() {
                    Ok(p) => {
                        opt.port = p;
                        port_explicit = true;
                    }
                    Err(_) => {
                        eprintln!("downloader: invalid value for {}: {}", key, v);
                        return Err(64);
                    }
                }
            }
            "--timeout" => {
                let v = take_value(&args, &mut i, inline, &key)?;
                match v.parse::<f64>() {
                    Ok(x) => opt.timeout_sec = x,
                    Err(_) => {
                        eprintln!("downloader: invalid value for {}: {}", key, v);
                        return Err(64);
                    }
                }
            }
            "--progress-interval" => {
                let v = take_value(&args, &mut i, inline, &key)?;
                match v.parse::<f64>() {
                    Ok(x) => opt.progress_interval = x,
                    Err(_) => {
                        eprintln!("downloader: invalid value for {}: {}", key, v);
                        return Err(64);
                    }
                }
            }
            "--force" => opt.force = true,
            "--progress" | "--progress-json" => opt.progress_json = true,
            "--list-files" => opt.list_files = true,
            "--verbose" => opt.verbose = true,
            _ => {
                eprintln!("downloader: unknown option {}", arg);
                eprint!("{}", usage_text(opt.version));
                return Err(64);
            }
        }
        i += 1;
    }
    if let Some(addr) = positional_addr {
        apply_host_arg(&mut opt, &addr, port_explicit)?;
    }
    if opt.out_dir.is_empty() && !opt.list_files {
        eprintln!("downloader: --out DIR is required (unless --list-files)");
        return Err(64);
    }
    Ok(opt)
}

fn main() {
    install_signals();
    let opt = match parse_args() {
        Ok(o) => o,
        Err(code) => std::process::exit(code),
    };
    let mut out = Output::new(&opt);
    let rc = match Session::new(&opt, &mut out) {
        Ok(mut session) => session.run(),
        Err(e) => {
            let line = format!("[error] {}", e);
            out.line(&line);
            1
        }
    };
    if STOP.load(Ordering::SeqCst) {
        out.line("[exit] interrupted");
        std::process::exit(0);
    }
    std::process::exit(rc);
}
