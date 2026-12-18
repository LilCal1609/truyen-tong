pub const ICON_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#22d3ee"/>
      <stop offset="100%" stop-color="#3b82f6"/>
    </linearGradient>
  </defs>
  <rect width="512" height="512" rx="112" fill="#0d111a"/>
  <rect x="24" y="24" width="464" height="464" rx="92" fill="none" stroke="url(#g)" stroke-width="14" opacity="0.35"/>
  <path d="M148 214h164l-42-42a18 18 0 0 1 25-25l74 74a18 18 0 0 1 0 25l-74 74a18 18 0 0 1-25-25l42-42H148a18 18 0 0 1 0-36z" fill="url(#g)"/>
  <path d="M364 334H200l42 42a18 18 0 0 1-25 25l-74-74a18 18 0 0 1 0-25l74-74a18 18 0 0 1 25 25l-42 42h164a18 18 0 0 1 0 36z" fill="#e2e8f0" opacity="0.9"/>
</svg>"##;

pub const MANIFEST_JSON: &str = r##"{
  "name": "Truyền Tống — 0% Nén",
  "short_name": "Truyền Tống",
  "description": "Truyền video, ảnh và file gốc 2 chiều giữa Máy tính và Điện thoại qua Wi-Fi không mất nét.",
  "start_url": "/",
  "display": "standalone",
  "background_color": "#0b0e14",
  "theme_color": "#0b0e14",
  "icons": [
    {
      "src": "/icon.svg",
      "sizes": "any",
      "type": "image/svg+xml",
      "purpose": "any maskable"
    }
  ]
}"##;

pub const SW_JS: &str = r##"self.addEventListener('install', () => self.skipWaiting());
self.addEventListener('activate', (e) => e.waitUntil(self.clients.claim()));
self.addEventListener('fetch', () => {});
"##;

pub const INDEX_HTML: &str = r##"<!doctype html>
<html lang="vi">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<meta name="theme-color" content="#0b0e14">
<meta name="apple-mobile-web-app-capable" content="yes">
<meta name="apple-mobile-web-app-status-bar-style" content="black-translucent">
<meta name="apple-mobile-web-app-title" content="Truyền Tống">
<link rel="manifest" href="/manifest.webmanifest">
<link rel="icon" href="/icon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/icon.svg">
<title>Truyền Tống — 0% Nén (PC ⇄ Điện thoại)</title>
<style>
  :root {
    --bg: #0b0e14;
    --panel: #131823;
    --panel-2: #19202e;
    --border: #252e42;
    --text: #eef2f8;
    --muted: #8b96ad;
    --accent: #22d3ee;
    --accent-2: #3b82f6;
    --ok: #34d399;
    --warn: #fbbf24;
    --err: #f87171;
    --radius: 16px;
  }
  * { box-sizing: border-box; -webkit-tap-highlight-color: transparent; }
  html, body {
    margin: 0; padding: 0; background: var(--bg); color: var(--text);
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    min-height: 100%; line-height: 1.45;
  }
  .wrap { max-width: 1040px; margin: 0 auto; padding: 20px 16px 48px; }
  header {
    display: flex; align-items: center; justify-content: space-between;
    gap: 12px; margin-bottom: 20px; flex-wrap: wrap;
  }
  .brand { display: flex; align-items: center; gap: 12px; }
  .brand img { width: 38px; height: 38px; border-radius: 10px; }
  .brand h1 { font-size: 19px; margin: 0; font-weight: 700; letter-spacing: -0.2px; }
  .brand .sub { font-size: 12px; color: var(--muted); }
  .pill {
    display: inline-flex; align-items: center; gap: 7px;
    padding: 6px 12px; border-radius: 999px; font-size: 12px; font-weight: 600;
    background: rgba(34, 211, 238, 0.1); border: 1px solid rgba(34, 211, 238, 0.28);
    color: var(--accent);
  }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--ok); box-shadow: 0 0 8px var(--ok); }
  .btn {
    appearance: none; border: 1px solid var(--border); background: var(--panel-2);
    color: var(--text); border-radius: 11px; padding: 10px 15px; font-size: 13.5px;
    font-weight: 600; cursor: pointer; text-decoration: none;
    display: inline-flex; align-items: center; justify-content: center; gap: 8px;
    transition: transform .08s ease, border-color .15s ease, background .15s ease;
  }
  .btn:hover { border-color: #3a4763; background: #20293b; }
  .btn:active { transform: scale(0.98); }
  .btn-primary {
    background: linear-gradient(135deg, var(--accent), var(--accent-2));
    color: #061019; border: none;
  }
  .btn-primary:hover { filter: brightness(1.07); }
  .btn-sm { padding: 7px 12px; font-size: 12.5px; border-radius: 9px; }

  .grid { display: grid; grid-template-columns: 310px 1fr; gap: 18px; align-items: start; }
  .grid.mobile-only { grid-template-columns: 1fr; }
  @media (max-width: 820px) { .grid { grid-template-columns: 1fr; } }

  .card {
    background: var(--panel); border: 1px solid var(--border);
    border-radius: var(--radius); padding: 18px;
  }
  .card h2 {
    margin: 0 0 12px; font-size: 14px; font-weight: 700;
    color: #d6deed; letter-spacing: 0.2px; display: flex;
    align-items: center; justify-content: space-between; gap: 8px;
  }

  /* QR Panel */
  .qr-box {
    background: #ffffff; border-radius: 14px; padding: 12px;
    display: flex; align-items: center; justify-content: center;
    margin-bottom: 12px;
  }
  .qr-box img { width: 210px; height: 210px; display: block; }
  .ip-select {
    width: 100%; background: var(--bg); color: var(--text);
    border: 1px solid var(--border); border-radius: 10px;
    padding: 8px 10px; font-size: 13px; margin-bottom: 10px;
  }
  .url-row {
    display: flex; align-items: center; justify-content: space-between; gap: 8px;
    background: var(--bg); border: 1px solid var(--border);
    border-radius: 10px; padding: 8px 10px; font-family: ui-monospace, Consolas, monospace;
    font-size: 12.5px; color: var(--accent); margin-bottom: 10px; overflow: hidden;
  }
  .url-row span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .pin-row {
    display: flex; align-items: center; justify-content: space-between;
    background: rgba(52, 211, 153, 0.08); border: 1px solid rgba(52, 211, 153, 0.25);
    border-radius: 10px; padding: 8px 12px; margin-bottom: 12px; font-size: 13px;
  }
  .pin-code { font-family: ui-monospace, Consolas, monospace; font-size: 18px; font-weight: 800; letter-spacing: 3px; color: var(--ok); }
  .hint { font-size: 12px; color: var(--muted); margin: 8px 0 0; }
  .dir-path {
    font-family: ui-monospace, Consolas, monospace; font-size: 11.5px; color: var(--muted);
    word-break: break-all; margin: 10px 0 10px; padding: 8px 10px;
    background: var(--bg); border-radius: 8px; border: 1px solid #1d2433;
  }

  /* Upload Zone */
  .dropzone {
    border: 2px dashed #2e3a54; border-radius: var(--radius);
    background: linear-gradient(180deg, rgba(34,211,238,0.04), rgba(59,130,246,0.02));
    padding: 26px 18px; text-align: center; cursor: pointer;
    transition: border-color .15s ease, background .15s ease;
    margin-bottom: 16px;
  }
  .dropzone.drag { border-color: var(--accent); background: rgba(34, 211, 238, 0.1); }
  .dropzone .big { font-size: 16px; font-weight: 700; margin-bottom: 6px; }
  .dropzone .small { font-size: 12.5px; color: var(--muted); margin-bottom: 14px; }
  .dropzone input[type=file] { display: none; }

  /* Progress Queue */
  .queue { display: flex; flex-direction: column; gap: 10px; margin-bottom: 16px; }
  .q-item {
    background: var(--panel-2); border: 1px solid var(--border);
    border-radius: 12px; padding: 11px 13px;
  }
  .q-top { display: flex; justify-content: space-between; gap: 10px; font-size: 13px; margin-bottom: 6px; }
  .q-name { font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .q-stat { color: var(--accent); font-family: ui-monospace, Consolas, monospace; font-size: 12px; white-space: nowrap; }
  .bar { height: 6px; background: #0b0e14; border-radius: 99px; overflow: hidden; }
  .bar > i { display: block; height: 100%; width: 0%; background: linear-gradient(90deg, var(--accent), var(--accent-2)); transition: width .1s linear; }

  /* Files List */
  .files { display: flex; flex-direction: column; gap: 9px; }
  .file-row {
    display: flex; align-items: center; justify-content: space-between; gap: 12px;
    background: var(--panel-2); border: 1px solid #222b3e;
    border-radius: 12px; padding: 11px 13px;
  }
  .file-left { display: flex; align-items: center; gap: 11px; min-width: 0; flex: 1; }
  .badge {
    flex-shrink: 0; width: 42px; height: 42px; border-radius: 10px;
    display: flex; align-items: center; justify-content: center;
    font-size: 11px; font-weight: 800; letter-spacing: 0.4px;
    background: rgba(34,211,238,0.12); color: var(--accent); border: 1px solid rgba(34,211,238,0.22);
  }
  .badge.img { background: rgba(52,211,153,0.12); color: var(--ok); border-color: rgba(52,211,153,0.24); }
  .badge.aud { background: rgba(251,191,36,0.12); color: var(--warn); border-color: rgba(251,191,36,0.24); }
  .badge.oth { background: rgba(148,163,184,0.12); color: #cbd5e1; border-color: rgba(148,163,184,0.22); }
  .file-meta { min-width: 0; }
  .file-name { font-size: 14px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .file-info { font-size: 12px; color: var(--muted); }
  .file-actions { display: flex; gap: 8px; flex-shrink: 0; }
  .empty { text-align: center; padding: 28px 12px; color: var(--muted); font-size: 13.5px; }

  /* PIN Screen */
  .pin-gate {
    max-width: 360px; margin: 64px auto; text-align: center;
    background: var(--panel); border: 1px solid var(--border);
    border-radius: 20px; padding: 28px 22px;
  }
  .pin-input {
    width: 100%; text-align: center; font-size: 28px; font-weight: 800;
    letter-spacing: 10px; padding: 14px; border-radius: 12px;
    background: var(--bg); color: var(--text); border: 1px solid var(--border);
    margin: 14px 0 12px; font-family: ui-monospace, Consolas, monospace;
  }
  .pin-err { color: var(--err); font-size: 13px; min-height: 20px; margin-bottom: 8px; }

  /* Preview Modal */
  .modal {
    position: fixed; inset: 0; background: rgba(5, 7, 11, 0.86);
    display: none; align-items: center; justify-content: center;
    padding: 16px; z-index: 99;
  }
  .modal.open { display: flex; }
  .modal-inner {
    background: var(--panel); border: 1px solid var(--border);
    border-radius: 16px; max-width: 92vw; max-height: 88vh;
    padding: 14px; display: flex; flex-direction: column; gap: 10px;
  }
  .modal-head { display: flex; justify-content: space-between; align-items: center; gap: 12px; font-size: 13.5px; font-weight: 600; }
  .modal-body video, .modal-body img { max-width: 84vw; max-height: 70vh; border-radius: 10px; background: #000; display: block; }

  .toast {
    position: fixed; bottom: 20px; left: 50%; transform: translateX(-50%);
    background: #1e293b; color: #f8fafc; border: 1px solid #334155;
    padding: 10px 16px; border-radius: 999px; font-size: 13px; font-weight: 600;
    opacity: 0; pointer-events: none; transition: opacity .2s ease; z-index: 120;
  }
  .toast.show { opacity: 1; }
  .hidden { display: none !important; }
  @media (max-width: 520px) {
    .file-row { flex-direction: column; align-items: stretch; }
    .file-actions { justify-content: flex-end; }
  }
</style>
</head>
<body>
<div class="wrap">
  <header>
    <div class="brand">
      <img src="/icon.svg" alt="Truyền Tống">
      <div>
        <h1>Truyền Tống</h1>
        <div class="sub">Truyền file gốc 2 chiều PC ⇄ Điện thoại • 0% nén</div>
      </div>
    </div>
    <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
      <button id="btnInstall" class="btn btn-sm hidden">Cài lên màn hình chính</button>
      <span class="pill"><i class="dot"></i><span id="modeBadge">Đang kết nối...</span></span>
    </div>
  </header>

  <!-- PIN Gate for remote devices without QR cookie -->
  <section id="pinGate" class="pin-gate hidden">
    <h2 style="margin:0 0 6px;font-size:18px">Nhập mã PIN trên Máy tính</h2>
    <div class="sub" style="color:var(--muted);font-size:13px">Quét lại mã QR trên PC hoặc nhập 4 số PIN để mở kho truyền tống.</div>
    <input id="pinInput" class="pin-input" type="tel" inputmode="numeric" maxlength="4" placeholder="••••" autocomplete="off">
    <div id="pinErr" class="pin-err"></div>
    <button id="pinSubmit" class="btn btn-primary" style="width:100%">Kết nối ngay</button>
  </section>

  <!-- Main Workspace -->
  <main id="appMain" class="grid hidden">
    <!-- Left Card: PC Connect Panel (shown only on localhost PC) -->
    <aside id="pcPanel" class="card hidden">
      <h2>Quét QR bằng Điện thoại</h2>
      <div class="qr-box"><img id="qrImg" alt="QR Code"></div>
      <select id="ipSelect" class="ip-select hidden" title="Chọn địa chỉ mạng Wi-Fi / Hotspot"></select>
      <div class="url-row">
        <span id="lanUrl">...</span>
        <button id="btnCopyUrl" class="btn btn-sm">Copy</button>
      </div>
      <div class="pin-row">
        <span>Mã PIN bảo vệ</span>
        <span id="pinDisplay" class="pin-code">----</span>
      </div>
      <button id="btnOpenFolder" class="btn" style="width:100%">Mở thư mục lưu trên PC</button>
      <div id="dirPath" class="dir-path"></div>
      <p class="hint">
        • Máy tính & Điện thoại dùng chung Wi-Fi (hoặc phát Hotspot từ điện thoại).<br>
        • Trên điện thoại, bấm <b>Thêm vào màn hình chính</b> để dùng như app thật.
      </p>
    </aside>

    <!-- Right / Primary Area -->
    <section>
      <div class="card" style="margin-bottom:16px">
        <div id="dropzone" class="dropzone">
          <div class="big" id="dropTitle">Gửi Video / Ảnh / File gốc (0% nén)</div>
          <div class="small" id="dropSub">Kéo thả file vào đây hoặc bấm chọn nhiều file cùng lúc • Giữ nguyên 100% bitrate, 60fps & 4K</div>
          <button type="button" id="btnPick" class="btn btn-primary">Chọn file để truyền tống</button>
          <input id="fileInput" type="file" multiple>
        </div>
        <div id="queue" class="queue hidden"></div>
        <div id="iosTip" class="hint hidden" style="margin-top:0">
          Mẹo iPhone: chọn từ <b>Tệp (Files)</b> hoặc giữ nguyên định dạng gốc để iOS không tự chuyển đổi video 4K/HEVC.
        </div>
      </div>

      <div class="card">
        <h2>
          <span>Kho Truyền Tống (<span id="fileCount">0</span>)</span>
          <button id="btnRefresh" class="btn btn-sm">Làm mới</button>
        </h2>
        <div id="fileList" class="files"></div>
      </div>
    </section>
  </main>
</div>

<!-- Preview Modal -->
<div id="previewModal" class="modal">
  <div class="modal-inner">
    <div class="modal-head">
      <span id="previewTitle"></span>
      <button id="btnCloseModal" class="btn btn-sm">Đóng</button>
    </div>
    <div id="previewBody" class="modal-body"></div>
  </div>
</div>

<div id="toast" class="toast"></div>

<script>
(() => {
  const $ = (id) => document.getElementById(id);
  let appInfo = null;
  let deferredPrompt = null;
  let currentIp = '';

  if ('serviceWorker' in navigator) {
    navigator.serviceWorker.register('/sw.js').catch(() => {});
  }

  window.addEventListener('beforeinstallprompt', (e) => {
    e.preventDefault();
    deferredPrompt = e;
    $('btnInstall').classList.remove('hidden');
  });

  $('btnInstall').addEventListener('click', async () => {
    if (deferredPrompt) {
      deferredPrompt.prompt();
      await deferredPrompt.userChoice;
      deferredPrompt = null;
      $('btnInstall').classList.add('hidden');
    } else {
      toast('Trên Safari iPhone: bấm nút Chia sẻ → "Thêm vào MH chính"');
    }
  });

  const isIOS = /iPhone|iPad|iPod/i.test(navigator.userAgent);
  const isStandalone = window.matchMedia('(display-mode: standalone)').matches || navigator.standalone;
  if (isIOS && !isStandalone) {
    $('btnInstall').classList.remove('hidden');
  }

  function toast(msg) {
    const el = $('toast');
    el.textContent = msg;
    el.classList.add('show');
    clearTimeout(toast._t);
    toast._t = setTimeout(() => el.classList.remove('show'), 2600);
  }

  function fmtSize(bytes) {
    if (bytes < 1024) return bytes + ' B';
    const units = ['KB', 'MB', 'GB', 'TB'];
    let v = bytes / 1024, i = 0;
    while (v >= 1024 && i < units.length - 1) { v /= 1024; i++; }
    return v.toFixed(v >= 100 ? 0 : v >= 10 ? 1 : 2) + ' ' + units[i];
  }

  function fmtTime(ms) {
    if (!ms) return '';
    const d = new Date(ms);
    return d.toLocaleTimeString('vi-VN', { hour: '2-digit', minute: '2-digit' }) + ' • ' +
           d.toLocaleDateString('vi-VN', { day: '2-digit', month: '2-digit' });
  }

  function fileKind(name) {
    const ext = (name.split('.').pop() || '').toLowerCase();
    if (['mp4','mov','mkv','webm','avi','m4v'].includes(ext)) return { tag: 'VID', cls: '', preview: 'video' };
    if (['jpg','jpeg','png','webp','gif','heic','bmp'].includes(ext)) return { tag: 'ẢNH', cls: 'img', preview: 'image' };
    if (['mp3','wav','m4a','flac','aac','ogg'].includes(ext)) return { tag: 'NHẠC', cls: 'aud', preview: null };
    return { tag: 'FILE', cls: 'oth', preview: null };
  }

  async function init() {
    const r = await fetch('/api/info', { cache: 'no-store' });
    if (r.status === 401) {
      $('modeBadge').textContent = 'Cần mã PIN';
      $('pinGate').classList.remove('hidden');
      $('appMain').classList.add('hidden');
      $('pinInput').focus();
      return;
    }
    appInfo = await r.json();
    $('pinGate').classList.add('hidden');
    $('appMain').classList.remove('hidden');

    if (appInfo.isLocal) {
      $('modeBadge').textContent = 'Chế độ Máy tính (PC)';
      $('pcPanel').classList.remove('hidden');
      $('appMain').classList.remove('mobile-only');
      $('pinDisplay').textContent = appInfo.pin || '----';
      $('dirPath').textContent = appInfo.storageDir || '';
      const sel = $('ipSelect');
      sel.innerHTML = '';
      (appInfo.ips || ['127.0.0.1']).forEach((ip) => {
        const opt = document.createElement('option');
        opt.value = ip;
        opt.textContent = 'Mạng LAN: ' + ip;
        sel.appendChild(opt);
      });
      if ((appInfo.ips || []).length > 1) sel.classList.remove('hidden');
      setSelectedIp((appInfo.ips && appInfo.ips[0]) || '127.0.0.1');
      sel.onchange = () => setSelectedIp(sel.value);
    } else {
      $('modeBadge').textContent = 'Đã nối Máy tính • 0% Nén';
      $('pcPanel').classList.add('hidden');
      $('appMain').classList.add('mobile-only');
      $('dropTitle').textContent = 'Gửi Video / Ảnh gốc lên Máy tính';
      $('dropSub').textContent = 'Truyền thẳng qua Wi-Fi không nén • Giữ nguyên độ nét gốc';
      if (isIOS) $('iosTip').classList.remove('hidden');
    }

    await loadFiles();
    setInterval(loadFiles, 2500);
  }

  function setSelectedIp(ip) {
    currentIp = ip;
    const url = `http://${ip}:${appInfo.port}`;
    $('lanUrl').textContent = url;
    $('qrImg').src = `/api/qr.svg?ip=${encodeURIComponent(ip)}&t=${Date.now()}`;
  }

  async function submitPin() {
    const pin = $('pinInput').value.trim();
    if (pin.length < 4) return;
    $('pinErr').textContent = '';
    const r = await fetch('/api/auth', {
      method: 'POST',
      headers: { 'X-Pin': pin },
      body: pin
    });
    if (r.ok) {
      await init();
    } else {
      $('pinErr').textContent = 'Sai mã PIN — hãy xem 4 số hiển thị trên Máy tính.';
      $('pinInput').select();
    }
  }
  $('pinSubmit').onclick = submitPin;
  $('pinInput').addEventListener('input', () => {
    if ($('pinInput').value.trim().length === 4) submitPin();
  });
  $('pinInput').addEventListener('keydown', (e) => { if (e.key === 'Enter') submitPin(); });

  $('btnCopyUrl').onclick = async () => {
    const url = `http://${currentIp}:${appInfo.port}/?pin=${appInfo.pin}`;
    try { await navigator.clipboard.writeText(url); toast('Đã copy link kèm PIN!'); }
    catch { toast('Link: ' + url); }
  };
  $('btnOpenFolder').onclick = async () => {
    await fetch('/api/open-folder', { method: 'POST' });
    toast('Đã mở thư mục TruyenTong');
  };
  $('btnRefresh').onclick = () => loadFiles(true);

  let lastHash = '';
  async function loadFiles(force = false) {
    try {
      const r = await fetch('/api/files', { cache: 'no-store' });
      if (!r.ok) return;
      const data = await r.json();
      const files = data.files || [];
      const hash = JSON.stringify(files);
      if (!force && hash === lastHash) return;
      lastHash = hash;
      $('fileCount').textContent = files.length;

      const list = $('fileList');
      list.innerHTML = '';
      if (!files.length) {
        list.innerHTML = '<div class="empty">Chưa có file nào. Chọn hoặc kéo thả video/ảnh ở trên để truyền tống ngay!</div>';
        return;
      }

      files.forEach((f) => {
        const k = fileKind(f.name);
        const dlUrl = '/api/download/' + encodeURIComponent(f.name);
        const row = document.createElement('div');
        row.className = 'file-row';

        const left = document.createElement('div');
        left.className = 'file-left';
        left.innerHTML = `<div class="badge ${k.cls}">${k.tag}</div>`;

        const meta = document.createElement('div');
        meta.className = 'file-meta';
        const nm = document.createElement('div');
        nm.className = 'file-name';
        nm.textContent = f.name;
        nm.title = f.name;
        const inf = document.createElement('div');
        inf.className = 'file-info';
        inf.textContent = `${fmtSize(f.size)}  •  ${fmtTime(f.modifiedMs)}`;
        meta.append(nm, inf);
        left.appendChild(meta);

        const acts = document.createElement('div');
        acts.className = 'file-actions';

        if (k.preview) {
          const prevBtn = document.createElement('button');
          prevBtn.className = 'btn btn-sm';
          prevBtn.textContent = 'Xem';
          prevBtn.onclick = () => openPreview(f.name, dlUrl + '?preview=1', k.preview);
          acts.appendChild(prevBtn);
        }

        const dl = document.createElement('a');
        dl.className = 'btn btn-primary btn-sm';
        dl.href = dlUrl;
        dl.download = f.name;
        dl.textContent = 'Tải gốc';
        acts.appendChild(dl);

        row.append(left, acts);
        list.appendChild(row);
      });
    } catch {}
  }

  function openPreview(name, url, kind) {
    $('previewTitle').textContent = name;
    const body = $('previewBody');
    body.innerHTML = '';
    if (kind === 'video') {
      const v = document.createElement('video');
      v.src = url; v.controls = true; v.autoplay = true; v.playsInline = true;
      body.appendChild(v);
    } else {
      const img = document.createElement('img');
      img.src = url; img.alt = name;
      body.appendChild(img);
    }
    $('previewModal').classList.add('open');
  }

  function closePreview() {
    $('previewModal').classList.remove('open');
    $('previewBody').innerHTML = '';
  }
  $('btnCloseModal').onclick = closePreview;
  $('previewModal').onclick = (e) => { if (e.target === $('previewModal')) closePreview(); };

  // Upload queue (raw binary streaming via XHR.send(file) — 0% compression, constant memory)
  const dz = $('dropzone');
  const fi = $('fileInput');
  $('btnPick').onclick = (e) => { e.stopPropagation(); fi.click(); };
  dz.onclick = () => fi.click();
  dz.ondragover = (e) => { e.preventDefault(); dz.classList.add('drag'); };
  dz.ondragleave = () => dz.classList.remove('drag');
  dz.ondrop = (e) => {
    e.preventDefault();
    dz.classList.remove('drag');
    if (e.dataTransfer && e.dataTransfer.files.length) uploadFiles(e.dataTransfer.files);
  };
  fi.onchange = () => {
    if (fi.files && fi.files.length) uploadFiles(fi.files);
    fi.value = '';
  };

  async function uploadFiles(fileList) {
    const q = $('queue');
    q.classList.remove('hidden');
    for (const file of Array.from(fileList)) {
      await uploadSingle(file, q);
    }
    await loadFiles(true);
  }

  function uploadSingle(file, container) {
    return new Promise((resolve) => {
      const item = document.createElement('div');
      item.className = 'q-item';
      const top = document.createElement('div');
      top.className = 'q-top';
      const nm = document.createElement('span');
      nm.className = 'q-name';
      nm.textContent = file.name;
      const st = document.createElement('span');
      st.className = 'q-stat';
      st.textContent = '0%';
      top.append(nm, st);
      const bar = document.createElement('div');
      bar.className = 'bar';
      const fill = document.createElement('i');
      bar.appendChild(fill);
      item.append(top, bar);
      container.prepend(item);

      const xhr = new XMLHttpRequest();
      const t0 = performance.now();
      xhr.open('POST', '/api/upload?name=' + encodeURIComponent(file.name));
      xhr.setRequestHeader('Content-Type', 'application/octet-stream');

      xhr.upload.onprogress = (e) => {
        if (!e.lengthComputable) return;
        const pct = Math.min(100, (e.loaded / e.total) * 100);
        const dt = Math.max(0.05, (performance.now() - t0) / 1000);
        const mbps = (e.loaded / (1024 * 1024)) / dt;
        fill.style.width = pct.toFixed(1) + '%';
        st.textContent = `${pct.toFixed(0)}% • ${mbps.toFixed(1)} MB/s`;
      };

      xhr.onload = () => {
        if (xhr.status >= 200 && xhr.status < 300) {
          fill.style.width = '100%';
          fill.style.background = 'var(--ok)';
          st.style.color = 'var(--ok)';
          st.textContent = `Xong (${fmtSize(file.size)})`;
          toast('Đã truyền xong: ' + file.name);
        } else {
          fill.style.background = 'var(--err)';
          st.style.color = 'var(--err)';
          st.textContent = 'Lỗi ' + xhr.status;
        }
        resolve();
      };
      xhr.onerror = () => {
        fill.style.background = 'var(--err)';
        st.style.color = 'var(--err)';
        st.textContent = 'Mất kết nối';
        resolve();
      };
      xhr.send(file);
    });
  }

  init();
})();
</script>
</body>
</html>
"##;
