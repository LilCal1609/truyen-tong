use crate::web;
use qrcode::{render::svg, QrCode};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

pub const DEFAULT_PORT: u16 = 8765;
const MAX_HEADER_BYTES: usize = 32 * 1024;
const STREAM_BUF_SIZE: usize = 64 * 1024;

static PART_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug)]
pub struct VaultFile {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub modified_ms: u128,
}

pub struct AppState {
    pub storage_dir: Mutex<PathBuf>,
    pub pin: String,
    pub port: u16,
    pub ips: Vec<String>,
    pub rev: AtomicU64,
    pub status_msg: Mutex<String>,
    pub repaint_ctx: Mutex<Option<egui::Context>>,
}

impl AppState {
    pub fn current_dir(&self) -> PathBuf {
        self.storage_dir.lock().unwrap().clone()
    }

    pub fn set_dir(&self, dir: PathBuf) -> io::Result<()> {
        fs::create_dir_all(&dir)?;
        *self.storage_dir.lock().unwrap() = dir;
        self.bump("Đã đổi thư mục kho Truyền Tống");
        Ok(())
    }

    pub fn set_status(&self, msg: impl Into<String>) {
        *self.status_msg.lock().unwrap() = msg.into();
        if let Some(ref ctx) = *self.repaint_ctx.lock().unwrap() {
            ctx.request_repaint();
        }
    }

    pub fn bump(&self, msg: impl Into<String>) {
        self.rev.fetch_add(1, Ordering::Relaxed);
        self.set_status(msg);
    }
}

struct HttpRequest {
    method: String,
    path: String,
    query: HashMap<String, String>,
    headers: HashMap<String, String>,
    body_prefix: Vec<u8>,
}

pub fn start_server() -> io::Result<Arc<AppState>> {
    let storage_dir = resolve_storage_dir();
    fs::create_dir_all(&storage_dir)?;

    let pin = std::env::var("TRUYENTONG_PIN")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(generate_pin);

    let preferred_port = std::env::var("TRUYENTONG_PORT")
        .ok()
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(DEFAULT_PORT);

    let (listener, port) = bind_listener(preferred_port)?;
    let ips = detect_lan_ips();

    let state = Arc::new(AppState {
        storage_dir: Mutex::new(storage_dir),
        pin,
        port,
        ips,
        rev: AtomicU64::new(1),
        status_msg: Mutex::new("Sẵn sàng truyền file 0% nén qua Wi-Fi & USB".into()),
        repaint_ctx: Mutex::new(None),
    });

    let srv_state = Arc::clone(&state);
    thread::spawn(move || {
        for incoming in listener.incoming().flatten() {
            let st = Arc::clone(&srv_state);
            thread::spawn(move || {
                let _ = handle_client(incoming, &st);
            });
        }
    });

    Ok(state)
}

pub fn list_available_drives() -> Vec<String> {
    #[cfg(windows)]
    {
        let mut out = Vec::new();
        for b in b'A'..=b'Z' {
            let root = format!("{}:\\", b as char);
            if Path::new(&root).exists() {
                out.push(root);
            }
        }
        out
    }
    #[cfg(not(windows))]
    {
        vec!["/".into()]
    }
}

pub fn adb_bin() -> Option<PathBuf> {
    let home = std::env::var("USERPROFILE").ok()?;
    let p = PathBuf::from(home).join(".local").join("platform-tools").join("adb.exe");
    if p.exists() { Some(p) } else { None }
}

pub fn adb_push_to_phone(local_path: &Path) -> Result<String, String> {
    let adb = adb_bin().ok_or_else(|| "Không tìm thấy ADB tại ~/.local/platform-tools/adb.exe".to_string())?;
    let fname = local_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| "Tên file không hợp lệ".to_string())?;

    let mut mkdir_cmd = Command::new(&adb);
    #[cfg(windows)]
    mkdir_cmd.creation_flags(0x0800_0000);
    let _ = mkdir_cmd.args(["shell", "mkdir", "-p", "/sdcard/Movies/TruyenTong"]).output();

    let remote = format!("/sdcard/Movies/TruyenTong/{}", fname);
    let mut push_cmd = Command::new(&adb);
    #[cfg(windows)]
    push_cmd.creation_flags(0x0800_0000);
    let out = push_cmd
        .args(["push", local_path.to_str().unwrap_or(""), &remote])
        .output()
        .map_err(|e| format!("Lỗi chạy ADB: {}", e))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "Chưa cắm điện thoại Android hoặc chưa bật USB Debugging".into()
        } else {
            err
        });
    }

    // Trigger Android MediaScanner so the video/photo appears in Phone Gallery immediately
    let mut scan_cmd = Command::new(&adb);
    #[cfg(windows)]
    scan_cmd.creation_flags(0x0800_0000);
    let uri = format!("file://{}", remote);
    let _ = scan_cmd
        .args([
            "shell", "am", "broadcast",
            "-a", "android.intent.action.MEDIA_SCANNER_SCAN_FILE",
            "-d", &uri,
        ])
        .output();

    Ok(format!("Đã đẩy bản gốc qua USB vào Album: Movies/TruyenTong/{}", fname))
}

pub fn list_vault_files(dir: &Path) -> Vec<VaultFile> {
    let mut entries = Vec::new();
    if let Ok(rd) = fs::read_dir(dir) {
        for item in rd.flatten() {
            let path = item.path();
            if !path.is_file() {
                continue;
            }
            let name = match path.file_name().and_then(|n| n.to_str()) {
                Some(n) if !n.starts_with('.') => n.to_string(),
                _ => continue,
            };
            let meta = match item.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            };
            let modified_ms = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis())
                .unwrap_or(0);
            entries.push(VaultFile {
                name,
                path,
                size: meta.len(),
                modified_ms,
            });
        }
    }
    entries.sort_by(|a, b| b.modified_ms.cmp(&a.modified_ms));
    entries
}

pub fn copy_files_into_vault(state: Arc<AppState>, sources: Vec<PathBuf>) {
    thread::spawn(move || {
        let dir = state.current_dir();
        let total = sources.len();
        let mut ok_count = 0usize;
        for (i, src) in sources.into_iter().enumerate() {
            if !src.is_file() {
                continue;
            }
            let raw_name = src.file_name().and_then(|s| s.to_str()).unwrap_or("file.bin");
            let Some(clean) = sanitize_filename(raw_name) else { continue; };
            // Skip copying if file is already inside the vault directory
            if src.parent() == Some(dir.as_path()) {
                ok_count += 1;
                continue;
            }
            state.set_status(format!("Đang nạp ({}/{}) {}...", i + 1, total, clean));
            let dest = unique_dest_path(&dir, &clean);
            if fs::copy(&src, &dest).is_ok() {
                ok_count += 1;
            }
        }
        state.bump(format!("Đã nạp {} file gốc (0% nén) vào Kho Truyền Tống!", ok_count));
    });
}

pub fn open_url(url: &str) {
    #[cfg(windows)]
    {
        let mut cmd = Command::new("cmd");
        cmd.args(["/C", "start", "", url]);
        cmd.creation_flags(0x0800_0000);
        let _ = cmd.spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = url;
    }
}

pub fn open_folder(dir: &Path) {
    #[cfg(windows)]
    {
        let _ = Command::new("explorer.exe").arg(dir).spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = dir;
    }
}

pub fn reveal_in_explorer(file: &Path) {
    #[cfg(windows)]
    {
        let _ = Command::new("explorer.exe")
            .arg(format!("/select,{}", file.display()))
            .spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = file;
    }
}

fn bind_listener(preferred_port: u16) -> io::Result<(TcpListener, u16)> {
    for offset in 0..20u16 {
        let port = preferred_port.saturating_add(offset);
        if let Ok(l) = TcpListener::bind(("0.0.0.0", port)) {
            return Ok((l, port));
        }
    }
    let l = TcpListener::bind(("0.0.0.0", 0))?;
    let port = l.local_addr()?.port();
    Ok((l, port))
}

fn resolve_storage_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("TRUYENTONG_DIR") {
        if !custom.trim().is_empty() {
            return PathBuf::from(custom);
        }
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        return PathBuf::from(profile).join("Downloads").join("TruyenTong");
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join("Downloads").join("TruyenTong");
    }
    PathBuf::from("TruyenTong")
}

fn generate_pin() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(123456);
    let pid = std::process::id() as u128;
    let mixed = nanos.wrapping_mul(6364136223846793005) ^ (pid.wrapping_shl(17));
    format!("{:04}", (mixed % 10000) as u32)
}

fn detect_lan_ips() -> Vec<String> {
    let mut ips: Vec<String> = Vec::new();
    for probe in ["8.8.8.8:80", "1.1.1.1:80", "192.168.1.1:80"] {
        if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
            if sock.connect(probe).is_ok() {
                if let Ok(local) = sock.local_addr() {
                    if let IpAddr::V4(v4) = local.ip() {
                        if !v4.is_loopback() && !v4.is_link_local() && !v4.is_unspecified() {
                            let s = v4.to_string();
                            if !ips.contains(&s) {
                                ips.push(s);
                            }
                        }
                    }
                }
            }
        }
    }

    #[cfg(windows)]
    {
        let mut cmd = Command::new("ipconfig");
        cmd.creation_flags(0x0800_0000);
        if let Ok(out) = cmd.output() {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                if line.contains("IPv4") || line.contains("IP Address") {
                    if let Some(ip_str) = line.split(':').last() {
                        let candidate = ip_str.trim().trim_end_matches("(Preferred)").trim();
                        if let Ok(v4) = candidate.parse::<std::net::Ipv4Addr>() {
                            if !v4.is_loopback() && !v4.is_link_local() && !v4.is_unspecified() {
                                let s = v4.to_string();
                                if !ips.contains(&s) {
                                    ips.push(s);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if ips.len() > 1 {
        let primary = ips[0].clone();
        ips[1..].sort_by_key(|ip| {
            if ip.starts_with("192.168.") { 0 }
            else if ip.starts_with("10.") { 1 }
            else if ip.starts_with("172.") { 2 }
            else { 3 }
        });
        if primary.starts_with("172.") {
            if let Some(pos) = ips.iter().position(|ip| ip.starts_with("192.168.")) {
                let wifi = ips.remove(pos);
                ips.insert(0, wifi);
            }
        }
    }

    if ips.is_empty() {
        ips.push("127.0.0.1".into());
    }
    ips
}

fn is_loopback(addr: Option<SocketAddr>) -> bool {
    addr.map(|a| a.ip().is_loopback()).unwrap_or(false)
}

fn ct_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn extract_cookie(headers: &HashMap<String, String>, key: &str) -> Option<String> {
    let raw = headers.get("cookie")?;
    for part in raw.split(';') {
        let mut kv = part.trim().splitn(2, '=');
        let k = kv.next()?.trim();
        let v = kv.next()?.trim();
        if k == key {
            return Some(v.to_string());
        }
    }
    None
}

fn is_authorized(req: &HttpRequest, is_local: bool, expected_pin: &str) -> bool {
    if is_local {
        return true;
    }
    if let Some(c) = extract_cookie(&req.headers, "tt_pin") {
        if ct_eq(&c, expected_pin) {
            return true;
        }
    }
    if let Some(h) = req.headers.get("x-pin") {
        if ct_eq(h.trim(), expected_pin) {
            return true;
        }
    }
    if let Some(q) = req.query.get("pin") {
        if ct_eq(q.trim(), expected_pin) {
            return true;
        }
    }
    false
}

fn read_http_request(stream: &mut TcpStream) -> io::Result<Option<HttpRequest>> {
    let mut buf = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    let header_end;

    loop {
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            if buf.is_empty() {
                return Ok(None);
            }
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "EOF in headers"));
        }
        buf.extend_from_slice(&chunk[..n]);
        if let Some(pos) = find_subsequence(&buf, b"\r\n\r\n") {
            header_end = pos;
            break;
        }
        if buf.len() > MAX_HEADER_BYTES {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Headers too large"));
        }
    }

    let header_str = String::from_utf8_lossy(&buf[..header_end]);
    let mut lines = header_str.split("\r\n");
    let request_line = lines
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Empty request"))?;

    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("").to_uppercase();
    let raw_target = parts.next().unwrap_or("/");

    let (raw_path, raw_query) = match raw_target.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (raw_target, None),
    };

    let path = percent_decode(raw_path);
    let mut query = HashMap::new();
    if let Some(qs) = raw_query {
        for pair in qs.split('&') {
            if pair.is_empty() {
                continue;
            }
            let (k, v) = match pair.split_once('=') {
                Some((k, v)) => (percent_decode(k), percent_decode(v)),
                None => (percent_decode(pair), String::new()),
            };
            query.insert(k, v);
        }
    }

    let mut headers = HashMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }

    let body_prefix = buf[header_end + 4..].to_vec();
    Ok(Some(HttpRequest {
        method,
        path,
        query,
        headers,
        body_prefix,
    }))
}

fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for &b in input.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn sanitize_filename(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let last_seg = trimmed
        .rsplit(|c| c == '/' || c == '\\')
        .next()
        .unwrap_or("")
        .trim();
    if last_seg.is_empty() || last_seg == "." || last_seg == ".." {
        return None;
    }

    let mut clean = String::with_capacity(last_seg.len());
    for ch in last_seg.chars() {
        if ch == '\0'
            || (ch as u32) < 0x20
            || matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
        {
            clean.push('_');
        } else {
            clean.push(ch);
        }
    }

    let clean = clean.trim_matches(|c| c == ' ' || c == '.').to_string();
    if clean.is_empty() || clean == "." || clean == ".." {
        return None;
    }

    let clean = if clean.chars().count() > 180 {
        let p = Path::new(&clean);
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or(&clean);
        let keep_stem: String = stem.chars().take(160).collect();
        if ext.is_empty() {
            keep_stem
        } else {
            let keep_ext: String = ext.chars().take(16).collect();
            format!("{}.{}", keep_stem, keep_ext)
        }
    } else {
        clean
    };

    let stem_upper = Path::new(&clean)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_uppercase();
    let is_reserved = matches!(
        stem_upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL"
            | "COM1" | "COM2" | "COM3" | "COM4" | "COM5" | "COM6" | "COM7" | "COM8" | "COM9"
            | "LPT1" | "LPT2" | "LPT3" | "LPT4" | "LPT5" | "LPT6" | "LPT7" | "LPT8" | "LPT9"
    );
    if is_reserved { Some(format!("_{}", clean)) } else { Some(clean) }
}

pub fn unique_dest_path(dir: &Path, clean_name: &str) -> PathBuf {
    let first = dir.join(clean_name);
    if !first.exists() {
        return first;
    }
    let p = Path::new(clean_name);
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or(clean_name);
    let ext = p.extension().and_then(|e| e.to_str());
    for idx in 1..10000u32 {
        let candidate_name = match ext {
            Some(e) if !e.is_empty() => format!("{} ({}).{}", stem, idx, e),
            _ => format!("{} ({})", stem, idx),
        };
        let candidate = dir.join(candidate_name);
        if !candidate.exists() {
            return candidate;
        }
    }
    dir.join(format!("{}_{}", PART_SEQ.fetch_add(1, Ordering::Relaxed), clean_name))
}

pub fn parse_range_header(header: &str, total_size: u64) -> Option<(u64, u64)> {
    if total_size == 0 {
        return None;
    }
    let spec = header.trim().strip_prefix("bytes=")?;
    let first_range = spec.split(',').next()?.trim();
    let (start_s, end_s) = first_range.split_once('-')?;

    if start_s.is_empty() {
        let suffix: u64 = end_s.parse().ok()?;
        if suffix == 0 {
            return None;
        }
        return Some((total_size.saturating_sub(suffix), total_size - 1));
    }

    let start: u64 = start_s.parse().ok()?;
    if start >= total_size {
        return None;
    }
    let end = if end_s.is_empty() {
        total_size - 1
    } else {
        end_s.parse::<u64>().ok()?.min(total_size - 1)
    };
    if end < start {
        return None;
    }
    Some((start, end))
}

fn mime_for_preview(filename: &str) -> &'static str {
    let ext = Path::new(filename)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "mp4" | "m4v" => "video/mp4",
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "heic" => "image/heic",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "m4a" => "audio/mp4",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

fn write_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    extra_headers: &[String],
    body: &[u8],
) -> io::Result<()> {
    let mut head = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n",
        status, content_type, body.len()
    );
    for h in extra_headers {
        head.push_str(h);
        head.push_str("\r\n");
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())?;
    if !body.is_empty() {
        stream.write_all(body)?;
    }
    stream.flush()
}

fn handle_client(mut stream: TcpStream, state: &AppState) -> io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(300)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(300)));
    let _ = stream.set_nodelay(true);

    let is_local = is_loopback(stream.peer_addr().ok());
    let req = match read_http_request(&mut stream)? {
        Some(r) => r,
        None => return Ok(()),
    };

    if req.method == "GET" && req.path == "/manifest.webmanifest" {
        return write_response(&mut stream, "200 OK", "application/manifest+json; charset=utf-8", &[], web::MANIFEST_JSON.as_bytes());
    }
    if req.method == "GET" && req.path == "/icon.svg" {
        return write_response(&mut stream, "200 OK", "image/svg+xml; charset=utf-8", &[], web::ICON_SVG.as_bytes());
    }
    if req.method == "GET" && req.path == "/sw.js" {
        return write_response(&mut stream, "200 OK", "application/javascript; charset=utf-8", &[], web::SW_JS.as_bytes());
    }

    if req.method == "GET" && (req.path == "/" || req.path == "/index.html") {
        if let Some(qpin) = req.query.get("pin") {
            if ct_eq(qpin.trim(), &state.pin) {
                let cookie = format!("Set-Cookie: tt_pin={}; Path=/; HttpOnly; SameSite=Lax; Max-Age=2592000", state.pin);
                let loc = "Location: /".to_string();
                return write_response(&mut stream, "302 Found", "text/plain", &[cookie, loc], b"");
            }
        }
        return write_response(&mut stream, "200 OK", "text/html; charset=utf-8", &[], web::INDEX_HTML.as_bytes());
    }

    if req.method == "POST" && req.path == "/api/auth" {
        let mut body = req.body_prefix.clone();
        let cl = req.headers.get("content-length").and_then(|s| s.parse::<usize>().ok()).unwrap_or(0).min(1024);
        if body.len() < cl {
            let mut rest = vec![0u8; cl - body.len()];
            let _ = stream.read_exact(&mut rest);
            body.extend_from_slice(&rest);
        }
        let body_str = String::from_utf8_lossy(&body);
        let pin_in = req.query.get("pin").cloned()
            .or_else(|| req.headers.get("x-pin").cloned())
            .unwrap_or_else(|| body_str.trim().to_string());

        if ct_eq(pin_in.trim(), &state.pin) {
            let cookie = format!("Set-Cookie: tt_pin={}; Path=/; HttpOnly; SameSite=Lax; Max-Age=2592000", state.pin);
            return write_response(&mut stream, "200 OK", "application/json; charset=utf-8", &[cookie], br#"{"ok":true}"#);
        }
        return write_response(&mut stream, "401 Unauthorized", "application/json; charset=utf-8", &[], br#"{"ok":false,"error":"Sai ma PIN"}"#);
    }

    if !is_authorized(&req, is_local, &state.pin) {
        return write_response(&mut stream, "401 Unauthorized", "application/json; charset=utf-8", &[], br#"{"error":"Unauthorized","needPin":true}"#);
    }

    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/api/info") => handle_info(&mut stream, state, is_local),
        ("GET", "/api/qr.svg") => {
            if !is_local {
                return write_response(&mut stream, "403 Forbidden", "text/plain", &[], b"Local only");
            }
            handle_qr(&mut stream, state, &req)
        }
        ("GET", "/api/files") => handle_list_files(&mut stream, state),
        ("POST", "/api/upload") => handle_upload(&mut stream, state, &req),
        ("POST", "/api/open-folder") => {
            if !is_local {
                return write_response(&mut stream, "403 Forbidden", "text/plain", &[], b"Local only");
            }
            open_folder(&state.current_dir());
            write_response(&mut stream, "200 OK", "application/json; charset=utf-8", &[], br#"{"ok":true}"#)
        }
        ("GET" | "HEAD", p) if p.starts_with("/api/download/") => {
            handle_download(&mut stream, state, &p["/api/download/".len()..], &req)
        }
        _ => write_response(&mut stream, "404 Not Found", "text/plain", &[], b"Not Found"),
    }
}

fn handle_info(stream: &mut TcpStream, state: &AppState, is_local: bool) -> io::Result<()> {
    let ips_json: Vec<String> = state.ips.iter().map(|ip| json_escape(ip)).collect();
    let pin_json = if is_local { json_escape(&state.pin) } else { "null".into() };
    let dir_json = if is_local { json_escape(&state.current_dir().to_string_lossy()) } else { "null".into() };
    let body = format!(
        r#"{{"isLocal":{},"port":{},"pin":{},"ips":[{}],"storageDir":{}}}"#,
        is_local, state.port, pin_json, ips_json.join(","), dir_json
    );
    write_response(stream, "200 OK", "application/json; charset=utf-8", &[], body.as_bytes())
}

fn handle_qr(stream: &mut TcpStream, state: &AppState, req: &HttpRequest) -> io::Result<()> {
    let ip = req.query.get("ip")
        .filter(|c| state.ips.iter().any(|allowed| allowed == *c))
        .cloned()
        .or_else(|| state.ips.first().cloned())
        .unwrap_or_else(|| "127.0.0.1".into());
    let url = format!("http://{}:{}/?pin={}", ip, state.port, state.pin);
    let Ok(code) = QrCode::new(url.as_bytes()) else {
        return write_response(stream, "500 Internal Server Error", "text/plain", &[], b"QR error");
    };
    let svg_xml = code.render::<svg::Color>()
        .min_dimensions(240, 240)
        .quiet_zone(true)
        .dark_color(svg::Color("#090b10"))
        .light_color(svg::Color("#ffffff"))
        .build();
    write_response(stream, "200 OK", "image/svg+xml; charset=utf-8", &[], svg_xml.as_bytes())
}

fn handle_list_files(stream: &mut TcpStream, state: &AppState) -> io::Result<()> {
    let entries = list_vault_files(&state.current_dir());
    let items_json: Vec<String> = entries
        .into_iter()
        .map(|f| format!(r#"{{"name":{},"size":{},"modifiedMs":{}}}"#, json_escape(&f.name), f.size, f.modified_ms))
        .collect();
    let body = format!(r#"{{"files":[{}]}}"#, items_json.join(","));
    write_response(stream, "200 OK", "application/json; charset=utf-8", &[], body.as_bytes())
}

fn handle_upload(stream: &mut TcpStream, state: &AppState, req: &HttpRequest) -> io::Result<()> {
    let raw_name = req.query.get("name").map(|s| s.as_str())
        .or_else(|| req.headers.get("x-filename").map(|s| s.as_str()))
        .unwrap_or("file.bin");

    let Some(clean_name) = sanitize_filename(raw_name) else {
        return write_response(stream, "400 Bad Request", "application/json; charset=utf-8", &[], br#"{"error":"Ten file khong hop le"}"#);
    };

    let Some(content_length) = req.headers.get("content-length").and_then(|v| v.parse::<u64>().ok()) else {
        return write_response(stream, "411 Length Required", "application/json; charset=utf-8", &[], br#"{"error":"Thieu Content-Length"}"#);
    };

    if req.headers.get("expect").map(|v| v.to_ascii_lowercase().contains("100-continue")).unwrap_or(false) {
        stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n")?;
        stream.flush()?;
    }

    let dir = state.current_dir();
    let part_id = PART_SEQ.fetch_add(1, Ordering::Relaxed);
    let temp_path = dir.join(format!(".tt_part_{}", part_id));
    state.set_status(format!("Đang nhận từ Điện thoại: {}...", clean_name));

    let write_res: io::Result<u64> = (|| {
        let mut out = File::create(&temp_path)?;
        let mut written: u64 = 0;

        if !req.body_prefix.is_empty() {
            let take = (req.body_prefix.len() as u64).min(content_length) as usize;
            out.write_all(&req.body_prefix[..take])?;
            written += take as u64;
        }

        let mut buf = vec![0u8; STREAM_BUF_SIZE];
        while written < content_length {
            let to_read = ((content_length - written) as usize).min(buf.len());
            let n = stream.read(&mut buf[..to_read])?;
            if n == 0 {
                return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "Ket noi bi ngat giua chung"));
            }
            out.write_all(&buf[..n])?;
            written += n as u64;
        }
        out.flush()?;
        Ok(written)
    })();

    let written = match write_res {
        Ok(n) => n,
        Err(e) => {
            let _ = fs::remove_file(&temp_path);
            let msg = format!(r#"{{"error":{}}}"#, json_escape(&e.to_string()));
            return write_response(stream, "400 Bad Request", "application/json; charset=utf-8", &[], msg.as_bytes());
        }
    };

    let dest_path = unique_dest_path(&dir, &clean_name);
    if let Err(e) = fs::rename(&temp_path, &dest_path) {
        let _ = fs::remove_file(&temp_path);
        let msg = format!(r#"{{"error":{}}}"#, json_escape(&e.to_string()));
        return write_response(stream, "500 Internal Server Error", "application/json; charset=utf-8", &[], msg.as_bytes());
    }

    let final_name = dest_path.file_name().and_then(|s| s.to_str()).unwrap_or(&clean_name);
    state.bump(format!("Đã nhận xong (0% nén): {}", final_name));

    let resp = format!(r#"{{"ok":true,"name":{},"size":{}}}"#, json_escape(final_name), written);
    write_response(stream, "200 OK", "application/json; charset=utf-8", &[], resp.as_bytes())
}

fn handle_download(stream: &mut TcpStream, state: &AppState, raw_name: &str, req: &HttpRequest) -> io::Result<()> {
    let Some(clean_name) = sanitize_filename(raw_name).filter(|n| n == raw_name && !n.starts_with('.')) else {
        return write_response(stream, "400 Bad Request", "text/plain", &[], b"Invalid name");
    };

    let path = state.current_dir().join(&clean_name);
    if !path.is_file() {
        return write_response(stream, "404 Not Found", "text/plain", &[], b"Not Found");
    }

    let mut file = File::open(&path)?;
    let total_size = file.metadata()?.len();
    let is_preview = req.query.get("preview").map(|v| v == "1").unwrap_or(false);
    let content_type = if is_preview { mime_for_preview(&clean_name) } else { "application/octet-stream" };

    let ascii_fallback: String = clean_name
        .chars()
        .map(|c| if c.is_ascii() && !matches!(c, '"' | '\\' | '\r' | '\n') { c } else { '_' })
        .collect();
    let utf8_encoded = percent_encode(&clean_name);
    let disp_type = if is_preview { "inline" } else { "attachment" };
    let disposition = format!("{}; filename=\"{}\"; filename*=UTF-8''{}", disp_type, ascii_fallback, utf8_encoded);

    let (status, start, end) = if let Some(range_hdr) = req.headers.get("range") {
        match parse_range_header(range_hdr, total_size) {
            Some((s, e)) => ("206 Partial Content", s, e),
            None => {
                let cr = format!("Content-Range: bytes */{}", total_size);
                return write_response(stream, "416 Range Not Satisfiable", "text/plain", &[cr], b"Range Not Satisfiable");
            }
        }
    } else if total_size == 0 {
        ("200 OK", 0, 0)
    } else {
        ("200 OK", 0, total_size - 1)
    };

    let send_len = if total_size == 0 { 0 } else { end - start + 1 };
    let mut head = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nContent-Disposition: {}\r\nCache-Control: no-store\r\nConnection: close\r\n",
        status, content_type, send_len, disposition
    );
    if status.starts_with("206") {
        head.push_str(&format!("Content-Range: bytes {}-{}/{}\r\n", start, end, total_size));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())?;

    if req.method == "HEAD" || send_len == 0 {
        return stream.flush();
    }
    if start > 0 {
        file.seek(SeekFrom::Start(start))?;
    }

    let mut remaining = send_len;
    let mut buf = vec![0u8; STREAM_BUF_SIZE];
    while remaining > 0 {
        let want = (remaining as usize).min(buf.len());
        let n = file.read(&mut buf[..want])?;
        if n == 0 {
            break;
        }
        stream.write_all(&buf[..n])?;
        remaining -= n as u64;
    }
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_filename_blocks_traversal_and_reserved() {
        assert_eq!(sanitize_filename("../evil.mp4").as_deref(), Some("evil.mp4"));
        assert_eq!(sanitize_filename(".."), None);
        assert_eq!(sanitize_filename("CON.mp4").as_deref(), Some("_CON.mp4"));
        assert_eq!(
            sanitize_filename("Không cảm xúc (4K 60fps).mp4").as_deref(),
            Some("Không cảm xúc (4K 60fps).mp4")
        );
    }

    #[test]
    fn test_parse_range_header() {
        assert_eq!(parse_range_header("bytes=0-99", 500), Some((0, 99)));
        assert_eq!(parse_range_header("bytes=100-", 500), Some((100, 499)));
        assert_eq!(parse_range_header("bytes=-50", 500), Some((450, 499)));
        assert_eq!(parse_range_header("bytes=600-700", 500), None);
    }

    #[test]
    fn test_streaming_upload_and_download_bit_exact() {
        let dir = std::env::temp_dir().join(format!("tt_app_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let state = Arc::new(AppState {
            storage_dir: Mutex::new(dir.clone()),
            pin: "4321".into(),
            port,
            ips: vec!["127.0.0.1".into()],
            rev: AtomicU64::new(1),
            status_msg: Mutex::new(String::new()),
            repaint_ctx: Mutex::new(None),
        });

        let srv_state = Arc::clone(&state);
        thread::spawn(move || {
            for incoming in listener.incoming().take(3) {
                if let Ok(s) = incoming {
                    let _ = handle_client(s, &srv_state);
                }
            }
        });

        let payload: Vec<u8> = (0..260 * 1024usize)
            .map(|i| ((i.wrapping_mul(31) ^ (i >> 3)) & 0xFF) as u8)
            .collect();
        let name = "Video Không Nén 4K.mp4";
        let enc_name = percent_encode(name);

        // 1) Upload
        {
            let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
            let req = format!(
                "POST /api/upload?name={} HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                enc_name, payload.len()
            );
            s.write_all(req.as_bytes()).unwrap();
            s.write_all(&payload).unwrap();
            s.flush().unwrap();
            let mut resp = String::new();
            s.read_to_string(&mut resp).unwrap();
            assert!(resp.starts_with("HTTP/1.1 200 OK"));
        }

        // 2) Download & bit-exact compare
        {
            let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
            let req = format!("GET /api/download/{} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n", enc_name);
            s.write_all(req.as_bytes()).unwrap();
            let mut raw = Vec::new();
            s.read_to_end(&mut raw).unwrap();
            let split = find_subsequence(&raw, b"\r\n\r\n").unwrap();
            assert_eq!(&raw[split + 4..], payload.as_slice());
        }

        // 3) Range download
        {
            let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
            let req = format!("GET /api/download/{} HTTP/1.1\r\nHost: localhost\r\nRange: bytes=100-199\r\nConnection: close\r\n\r\n", enc_name);
            s.write_all(req.as_bytes()).unwrap();
            let mut raw = Vec::new();
            s.read_to_end(&mut raw).unwrap();
            let split = find_subsequence(&raw, b"\r\n\r\n").unwrap();
            assert_eq!(&raw[split + 4..], &payload[100..200]);
        }

        let _ = fs::remove_dir_all(&dir);
    }
}
