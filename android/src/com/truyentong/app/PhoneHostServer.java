package com.truyentong.app;

import android.content.ContentResolver;
import android.content.ContentValues;
import android.content.Context;
import android.content.res.AssetFileDescriptor;
import android.database.Cursor;
import android.media.MediaScannerConnection;
import android.net.Uri;
import android.os.Build;
import android.os.Environment;
import android.provider.MediaStore;
import android.provider.OpenableColumns;

import java.io.BufferedInputStream;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.InetSocketAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.net.URLDecoder;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.SecureRandom;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicInteger;

/**
 * Lightweight zero-dependency local HTTP server for Phone <-> Phone (and Android <-> iPhone)
 * raw 0%-compression file transfers on port 8765. Matches TruyenTong.exe discovery & PIN protocol.
 */
public class PhoneHostServer {

    public interface Listener {
        void onFilesChanged(List<SharedItem> items);
        void onLog(String msg);
    }

    public static class SharedItem {
        public final String id;
        public final String name;
        public final long size;
        public final Uri contentUri;
        public final File localFile;
        public final boolean incoming;

        public SharedItem(String id, String name, long size, Uri contentUri, File localFile, boolean incoming) {
            this.id = id;
            this.name = name;
            this.size = size;
            this.contentUri = contentUri;
            this.localFile = localFile;
            this.incoming = incoming;
        }
    }

    private final Context appCtx;
    private final int port;
    private final Listener listener;
    private final String pin;
    private final CopyOnWriteArrayList<SharedItem> items = new CopyOnWriteArrayList<>();
    private final AtomicInteger idSeq = new AtomicInteger(1);

    private volatile boolean running = false;
    private ServerSocket serverSocket;
    private ExecutorService pool;

    public PhoneHostServer(Context ctx, int port, Listener listener) {
        this.appCtx = ctx.getApplicationContext();
        this.port = port;
        this.listener = listener;
        SecureRandom rng = new SecureRandom();
        this.pin = String.format(Locale.US, "%04d", 1000 + rng.nextInt(9000));
    }

    public String getPin() { return pin; }
    public int getPort() { return port; }
    public boolean isRunning() { return running; }
    public List<SharedItem> getItems() { return new ArrayList<>(items); }

    public synchronized void start() throws IOException {
        if (running) return;
        ServerSocket ss = new ServerSocket();
        ss.setReuseAddress(true);
        ss.bind(new InetSocketAddress(port));
        this.serverSocket = ss;
        this.running = true;
        this.pool = Executors.newCachedThreadPool();

        Thread acceptThread = new Thread(() -> {
            while (running) {
                try {
                    Socket sock = ss.accept();
                    ExecutorService p = this.pool;
                    if (p != null && !p.isShutdown()) {
                        p.submit(() -> handleClient(sock));
                    } else {
                        safeClose(sock);
                    }
                } catch (IOException e) {
                    if (running) notifyLog("Lỗi kết nối: " + e.getMessage());
                }
            }
        }, "TruyenTong-PhoneHost");
        acceptThread.setDaemon(true);
        acceptThread.start();
        notifyLog("Đã bật phát ĐTH ↔ ĐTH tại cổng " + port + " (PIN: " + pin + ")");
    }

    public synchronized void stop() {
        running = false;
        if (serverSocket != null) {
            try { serverSocket.close(); } catch (IOException ignored) {}
            serverSocket = null;
        }
        if (pool != null) {
            pool.shutdownNow();
            pool = null;
        }
    }

    /** Add outgoing raw file picked via ACTION_OPEN_DOCUMENT (streams directly with 0 extra storage). */
    public void addOutgoingUri(Uri uri) {
        if (uri == null) return;
        String name = queryDisplayName(uri);
        long size = queryFileSize(uri);
        String id = "f" + idSeq.getAndIncrement();
        items.add(0, new SharedItem(id, sanitizeName(name), size, uri, null, false));
        notifyFiles();
        notifyLog("Sẵn sàng gửi gốc: " + name + (size > 0 ? " (" + fmtSize(size) + ")" : ""));
    }

    private void handleClient(Socket sock) {
        try {
            sock.setSoTimeout(30000);
            BufferedInputStream in = new BufferedInputStream(sock.getInputStream(), 65536);
            OutputStream out = sock.getOutputStream();

            String reqLine = readHeaderLine(in, 4096);
            if (reqLine == null || reqLine.isEmpty()) return;
            String[] parts = reqLine.split(" ");
            if (parts.length < 2) return;
            String method = parts[0].toUpperCase(Locale.US);
            String rawTarget = parts[1];

            Map<String, String> headers = new HashMap<>();
            int headerBytes = reqLine.length();
            while (true) {
                String line = readHeaderLine(in, 4096);
                if (line == null || line.isEmpty()) break;
                headerBytes += line.length();
                if (headerBytes > 16384) {
                    sendText(out, 431, "Header Too Large", "text/plain", "Header too large", null);
                    return;
                }
                int colon = line.indexOf(':');
                if (colon > 0) {
                    headers.put(line.substring(0, colon).trim().toLowerCase(Locale.US),
                            line.substring(colon + 1).trim());
                }
            }

            String path = rawTarget;
            String query = "";
            int qIdx = rawTarget.indexOf('?');
            if (qIdx >= 0) {
                path = rawTarget.substring(0, qIdx);
                query = rawTarget.substring(qIdx + 1);
            }
            Map<String, String> params = parseQuery(query);

            // 1. Public discovery manifest (identical to TruyenTong.exe so Auto-Scan finds this phone!)
            if ("GET".equals(method) && "/manifest.webmanifest".equals(path)) {
                String manifest = "{\"name\":\"Truyền Tống (Điện thoại)\",\"short_name\":\"Truyền Tống\",\"display\":\"standalone\"}";
                sendText(out, 200, "OK", "application/manifest+json; charset=utf-8", manifest, null);
                return;
            }

            // 2. PIN check (query ?pin=... or Cookie tt_pin=...)
            String qPin = params.get("pin");
            String cPin = extractCookie(headers.get("cookie"), "tt_pin");
            boolean qValid = pinEquals(qPin, this.pin);
            boolean authed = qValid || pinEquals(cPin, this.pin);
            String setCookie = qValid ? ("tt_pin=" + this.pin + "; Path=/; HttpOnly; SameSite=Lax") : null;

            if (!authed) {
                if ("GET".equals(method) && "/".equals(path)) {
                    sendText(out, 200, "OK", "text/html; charset=utf-8", buildPinHtml(qPin != null), null);
                } else {
                    sendText(out, 403, "Forbidden", "application/json; charset=utf-8", "{\"ok\":false,\"error\":\"Sai mã PIN\"}", null);
                }
                return;
            }

            // 3. Authenticated routes
            if ("GET".equals(method) && "/".equals(path)) {
                sendText(out, 200, "OK", "text/html; charset=utf-8", buildMainHtml(), setCookie);
            } else if ("GET".equals(method) && "/api/files".equals(path)) {
                sendText(out, 200, "OK", "application/json; charset=utf-8", buildFilesJson(), setCookie);
            } else if ("POST".equals(method) && "/api/upload".equals(path)) {
                handleUpload(in, out, headers, params);
            } else if ("GET".equals(method) && path.startsWith("/api/download/")) {
                String id = path.substring("/api/download/".length());
                handleDownload(out, id);
            } else {
                sendText(out, 404, "Not Found", "text/plain; charset=utf-8", "Not Found", null);
            }
        } catch (Exception ignored) {
        } finally {
            safeClose(sock);
        }
    }

    private void handleUpload(BufferedInputStream in, OutputStream out, Map<String, String> headers, Map<String, String> params) throws IOException {
        long contentLen = -1;
        String cl = headers.get("content-length");
        if (cl != null) {
            try { contentLen = Long.parseLong(cl.trim()); } catch (Exception ignored) {}
        }
        if (contentLen <= 0) {
            sendText(out, 400, "Bad Request", "application/json; charset=utf-8", "{\"ok\":false,\"error\":\"Thiếu Content-Length\"}", null);
            return;
        }
        String rawName = params.get("name");
        if (rawName == null || rawName.trim().isEmpty()) {
            rawName = "truyentong_" + System.currentTimeMillis() + ".bin";
        }
        String safeName = sanitizeName(rawName);
        String mime = guessMime(safeName);

        Uri savedUri = null;
        File savedFile = null;
        OutputStream fileOut = null;
        ContentResolver cr = appCtx.getContentResolver();

        try {
            if (Build.VERSION.SDK_INT >= 29) {
                ContentValues cv = new ContentValues();
                cv.put(MediaStore.Downloads.DISPLAY_NAME, safeName);
                cv.put(MediaStore.Downloads.MIME_TYPE, mime);
                cv.put(MediaStore.Downloads.RELATIVE_PATH, Environment.DIRECTORY_DOWNLOADS + "/TruyenTong");
                cv.put(MediaStore.Downloads.IS_PENDING, 1);
                savedUri = cr.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, cv);
                if (savedUri == null) throw new IOException("Không tạo được file trong Downloads/TruyenTong");
                fileOut = cr.openOutputStream(savedUri);
            } else {
                File dir = new File(Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS), "TruyenTong");
                if (!dir.exists()) dir.mkdirs();
                savedFile = uniqueFile(dir, safeName);
                fileOut = new FileOutputStream(savedFile);
            }

            if (fileOut == null) throw new IOException("Không mở được luồng ghi file");

            byte[] buf = new byte[65536];
            long remaining = contentLen;
            long written = 0;
            while (remaining > 0) {
                int toRead = (int) Math.min(buf.length, remaining);
                int r = in.read(buf, 0, toRead);
                if (r < 0) break;
                fileOut.write(buf, 0, r);
                remaining -= r;
                written += r;
            }
            fileOut.flush();
            fileOut.close();
            fileOut = null;

            if (written != contentLen) {
                if (savedUri != null) {
                    try { cr.delete(savedUri, null, null); } catch (Exception ignored) {}
                }
                if (savedFile != null) savedFile.delete();
                sendText(out, 400, "Incomplete", "application/json; charset=utf-8", "{\"ok\":false,\"error\":\"Tải lên bị ngắt giữa chừng\"}", null);
                return;
            }

            if (Build.VERSION.SDK_INT >= 29 && savedUri != null) {
                ContentValues done = new ContentValues();
                done.put(MediaStore.Downloads.IS_PENDING, 0);
                cr.update(savedUri, done, null, null);
            } else if (savedFile != null) {
                MediaScannerConnection.scanFile(appCtx, new String[]{ savedFile.getAbsolutePath() }, null, null);
            }

            String id = "f" + idSeq.getAndIncrement();
            items.add(0, new SharedItem(id, safeName, written, savedUri, savedFile, true));
            notifyFiles();
            notifyLog("Đã nhận gốc (0% nén): " + safeName + " (" + fmtSize(written) + ") → Downloads/TruyenTong");

            String resp = "{\"ok\":true,\"id\":\"" + id + "\",\"name\":\"" + jsonEsc(safeName) + "\",\"size\":" + written + "}";
            sendText(out, 200, "OK", "application/json; charset=utf-8", resp, null);
        } catch (Exception e) {
            if (fileOut != null) {
                try { fileOut.close(); } catch (IOException ignored) {}
            }
            if (savedUri != null && Build.VERSION.SDK_INT >= 29) {
                try { cr.delete(savedUri, null, null); } catch (Exception ignored) {}
            }
            sendText(out, 500, "Error", "application/json; charset=utf-8",
                    "{\"ok\":false,\"error\":\"" + jsonEsc(String.valueOf(e.getMessage())) + "\"}", null);
        }
    }

    private void handleDownload(OutputStream out, String id) throws IOException {
        SharedItem target = null;
        for (SharedItem it : items) {
            if (it.id.equals(id)) { target = it; break; }
        }
        if (target == null) {
            sendText(out, 404, "Not Found", "text/plain; charset=utf-8", "File not found", null);
            return;
        }
        InputStream fis = null;
        long size = target.size;
        try {
            if (target.contentUri != null) {
                fis = appCtx.getContentResolver().openInputStream(target.contentUri);
            } else if (target.localFile != null && target.localFile.exists()) {
                size = target.localFile.length();
                fis = new FileInputStream(target.localFile);
            }
            if (fis == null) {
                sendText(out, 404, "Not Found", "text/plain; charset=utf-8", "Cannot open file", null);
                return;
            }
            String encName = URLEncoder.encode(target.name, "UTF-8").replace("+", "%20");
            StringBuilder hdr = new StringBuilder();
            hdr.append("HTTP/1.1 200 OK\r\n");
            hdr.append("Content-Type: ").append(guessMime(target.name)).append("\r\n");
            hdr.append("Content-Disposition: attachment; filename*=UTF-8''").append(encName).append("\r\n");
            if (size > 0) hdr.append("Content-Length: ").append(size).append("\r\n");
            hdr.append("Cache-Control: no-store\r\n");
            hdr.append("Connection: close\r\n\r\n");
            out.write(hdr.toString().getBytes(StandardCharsets.UTF_8));

            byte[] buf = new byte[65536];
            int r;
            while ((r = fis.read(buf)) >= 0) {
                out.write(buf, 0, r);
            }
            out.flush();
            notifyLog("Đã gửi bản gốc: " + target.name);
        } finally {
            if (fis != null) {
                try { fis.close(); } catch (IOException ignored) {}
            }
        }
    }

    private String buildFilesJson() {
        StringBuilder sb = new StringBuilder("{\"ok\":true,\"files\":[");
        for (int i = 0; i < items.size(); i++) {
            SharedItem it = items.get(i);
            if (i > 0) sb.append(',');
            sb.append("{\"id\":\"").append(jsonEsc(it.id))
              .append("\",\"name\":\"").append(jsonEsc(it.name))
              .append("\",\"size\":").append(it.size)
              .append(",\"incoming\":").append(it.incoming)
              .append("}");
        }
        sb.append("]}");
        return sb.toString();
    }

    private String buildPinHtml(boolean wrong) {
        return "<!doctype html><html lang='vi'><head><meta charset='utf-8'>"
            + "<meta name='viewport' content='width=device-width,initial-scale=1'>"
            + "<title>Truyền Tống • Nhập PIN</title>"
            + "<style>body{margin:0;background:#0b0e14;color:#eef2f8;font-family:system-ui,sans-serif;display:flex;align-items:center;justify-content:center;min-height:100vh;padding:20px;box-sizing:border-box}"
            + ".card{width:100%;max-width:360px;background:#131823;border:1px solid #252e42;border-radius:16px;padding:22px;text-align:center}"
            + "h2{margin:0 0 8px;font-size:19px}p{margin:0 0 16px;color:#8b96ad;font-size:13px}"
            + ".err{color:#f87171;margin-bottom:12px;font-size:13px}"
            + "input{width:100%;box-sizing:border-box;padding:13px;border-radius:10px;border:1px solid #252e42;background:#0b0e14;color:#fff;font-size:20px;text-align:center;letter-spacing:6px;margin-bottom:14px}"
            + "button{width:100%;padding:13px;border:0;border-radius:11px;background:#22d3ee;color:#061019;font-weight:700;font-size:15px}</style></head><body>"
            + "<form class='card' method='GET' action='/'><h2>Truyền Tống • ĐTH ↔ ĐTH</h2>"
            + "<p>Nhập mã PIN 4 số đang hiện trên điện thoại phát</p>"
            + (wrong ? "<div class='err'>Mã PIN không đúng, thử lại nhé.</div>" : "")
            + "<input name='pin' type='tel' maxlength='4' placeholder='0000' autofocus required>"
            + "<button type='submit'>Kết nối ngay</button></form></body></html>";
    }

    private String buildMainHtml() {
        return "<!doctype html><html lang='vi'><head><meta charset='utf-8'>"
            + "<meta name='viewport' content='width=device-width,initial-scale=1'>"
            + "<title>Truyền Tống • ĐTH ↔ ĐTH</title>"
            + "<style>*{box-sizing:border-box}body{margin:0;background:#0b0e14;color:#eef2f8;font-family:system-ui,sans-serif;padding:16px}"
            + ".card{background:#131823;border:1px solid #252e42;border-radius:14px;padding:16px;margin-bottom:14px}"
            + "h3{margin:0 0 6px;font-size:16px}.sub{color:#8b96ad;font-size:12.5px;margin:0 0 12px}"
            + ".btn{display:block;width:100%;padding:13px;border:0;border-radius:11px;background:#22d3ee;color:#061019;font-weight:700;font-size:14.5px;text-align:center;cursor:pointer;text-decoration:none}"
            + ".bar{height:8px;background:#1d2536;border-radius:6px;overflow:hidden;margin-top:10px;display:none}"
            + ".bar>div{height:100%;width:0;background:#34d399;transition:width .1s}"
            + ".st{margin-top:8px;font-size:12.5px;color:#34d399}"
            + ".row{display:flex;align-items:center;justify-content:space-between;gap:10px;padding:10px 0;border-top:1px solid #1e2738}"
            + ".fn{font-size:13.5px;font-weight:600;word-break:break-all}.meta{font-size:11.5px;color:#8b96ad;margin-top:2px}"
            + ".dl{flex-shrink:0;padding:8px 12px;border-radius:9px;background:#1e3a5f;border:1px solid #22d3ee;color:#22d3ee;font-size:12.5px;font-weight:700;text-decoration:none}"
            + ".empty{color:#8b96ad;font-size:13px;text-align:center;padding:14px 0}</style></head><body>"
            + "<div class='card'><h3>Gửi Video / Ảnh gốc sang máy kia</h3>"
            + "<p class='sub'>Giữ nguyên 100% độ nét 4K 60fps • Lưu thẳng vào Downloads/TruyenTong</p>"
            + "<input id='picker' type='file' multiple style='display:none'>"
            + "<button class='btn' onclick=\"document.getElementById('picker').click()\">Chọn file để truyền tống (0% nén)</button>"
            + "<div class='bar' id='bar'><div id='fill'></div></div><div class='st' id='st'></div></div>"
            + "<div class='card'><h3>Kho file trên máy phát</h3>"
            + "<p class='sub'>Bấm Tải gốc để lưu nguyên bản vào điện thoại của bạn</p>"
            + "<div id='list'><div class='empty'>Đang tải danh sách...</div></div></div>"
            + "<script>"
            + "function fmt(b){if(b>=1073741824)return(b/1073741824).toFixed(2)+' GB';if(b>=1048576)return(b/1048576).toFixed(1)+' MB';return Math.max(1,Math.round(b/1024))+' KB';}"
            + "async function load(){try{let r=await fetch('/api/files');let d=await r.json();let el=document.getElementById('list');"
            + "if(!d.files||!d.files.length){el.innerHTML='<div class=\"empty\">Chưa có file nào. Trên máy phát bấm Chọn file hoặc gửi từ máy này lên!</div>';return;}"
            + "el.innerHTML=d.files.map(f=>`<div class='row'><div><div class='fn'>${f.name.replace(/[<>&]/g,'')}</div><div class='meta'>${fmt(f.size)} • ${f.incoming?'Đã nhận':'Từ máy phát'}</div></div><a class='dl' href='/api/download/${encodeURIComponent(f.id)}'>Tải gốc</a></div>`).join('');"
            + "}catch(e){}}"
            + "document.getElementById('picker').addEventListener('change',async function(ev){"
            + "let files=[...ev.target.files];if(!files.length)return;"
            + "let bar=document.getElementById('bar'),fill=document.getElementById('fill'),st=document.getElementById('st');"
            + "bar.style.display='block';"
            + "for(let i=0;i<files.length;i++){let f=files[i];"
            + "await new Promise((res,rej)=>{let xhr=new XMLHttpRequest();let t0=Date.now();"
            + "xhr.open('POST','/api/upload?name='+encodeURIComponent(f.name));"
            + "xhr.upload.onprogress=p=>{if(p.lengthComputable){let pct=Math.round(p.loaded*100/p.total);let dt=Math.max(0.1,(Date.now()-t0)/1000);let spd=(p.loaded/1048576/dt).toFixed(1);fill.style.width=pct+'%';st.textContent=`Đang gửi (${i+1}/${files.length}): ${f.name} — ${pct}% (${spd} MB/s)`;}};"
            + "xhr.onload=()=>xhr.status===200?res():rej(new Error('HTTP '+xhr.status));"
            + "xhr.onerror=()=>rej(new Error('Mất kết nối'));xhr.send(f);}).catch(e=>{st.style.color='#f87171';st.textContent='Lỗi: '+e.message;});}"
            + "st.style.color='#34d399';st.textContent='Đã gửi xong '+files.length+' file gốc (0% nén)!';ev.target.value='';load();});"
            + "load();setInterval(load,4000);"
            + "</script></body></html>";
    }

    private String queryDisplayName(Uri uri) {
        try (Cursor c = appCtx.getContentResolver().query(uri, new String[]{ OpenableColumns.DISPLAY_NAME }, null, null, null)) {
            if (c != null && c.moveToFirst()) {
                String n = c.getString(0);
                if (n != null && !n.trim().isEmpty()) return n;
            }
        } catch (Exception ignored) {}
        String seg = uri.getLastPathSegment();
        return (seg != null && !seg.isEmpty()) ? seg : ("file_" + System.currentTimeMillis() + ".bin");
    }

    private long queryFileSize(Uri uri) {
        try (Cursor c = appCtx.getContentResolver().query(uri, new String[]{ OpenableColumns.SIZE }, null, null, null)) {
            if (c != null && c.moveToFirst() && !c.isNull(0)) {
                long s = c.getLong(0);
                if (s > 0) return s;
            }
        } catch (Exception ignored) {}
        try (AssetFileDescriptor afd = appCtx.getContentResolver().openAssetFileDescriptor(uri, "r")) {
            if (afd != null && afd.getLength() > 0) return afd.getLength();
        } catch (Exception ignored) {}
        return 0;
    }

    private void notifyFiles() {
        if (listener != null) listener.onFilesChanged(getItems());
    }

    private void notifyLog(String msg) {
        if (listener != null) listener.onLog(msg);
    }

    static boolean pinEquals(String candidate, String expected) {
        if (candidate == null || expected == null) return false;
        return MessageDigest.isEqual(
                candidate.trim().getBytes(StandardCharsets.UTF_8),
                expected.getBytes(StandardCharsets.UTF_8)
        );
    }

    static String sanitizeName(String raw) {
        if (raw == null || raw.trim().isEmpty()) return "truyentong_file.bin";
        String s = raw.replace('\\', '_').replace('/', '_').replace(':', '_').replace("..", "_");
        StringBuilder clean = new StringBuilder();
        for (int i = 0; i < s.length(); i++) {
            char ch = s.charAt(i);
            if (ch >= 32 && ch != 127 && ch != '<' && ch != '>' && ch != '"' && ch != '|' && ch != '?' && ch != '*') {
                clean.append(ch);
            }
        }
        String out = clean.toString().trim();
        if (out.isEmpty()) return "truyentong_file.bin";
        return out.length() > 180 ? out.substring(out.length() - 180) : out;
    }

    private static File uniqueFile(File dir, String name) {
        File f = new File(dir, name);
        if (!f.exists()) return f;
        int dot = name.lastIndexOf('.');
        String base = dot > 0 ? name.substring(0, dot) : name;
        String ext = dot > 0 ? name.substring(dot) : "";
        for (int i = 1; i < 1000; i++) {
            File cand = new File(dir, base + "_" + i + ext);
            if (!cand.exists()) return cand;
        }
        return new File(dir, base + "_" + System.currentTimeMillis() + ext);
    }

    private static String guessMime(String name) {
        String l = name.toLowerCase(Locale.US);
        if (l.endsWith(".mp4") || l.endsWith(".m4v")) return "video/mp4";
        if (l.endsWith(".mov")) return "video/quicktime";
        if (l.endsWith(".mkv")) return "video/x-matroska";
        if (l.endsWith(".jpg") || l.endsWith(".jpeg")) return "image/jpeg";
        if (l.endsWith(".png")) return "image/png";
        if (l.endsWith(".heic")) return "image/heic";
        if (l.endsWith(".mp3")) return "audio/mpeg";
        if (l.endsWith(".wav")) return "audio/wav";
        return "application/octet-stream";
    }

    private static String readHeaderLine(BufferedInputStream in, int maxLen) throws IOException {
        ByteArrayOutputStream baos = new ByteArrayOutputStream();
        int prev = -1;
        while (baos.size() < maxLen) {
            int b = in.read();
            if (b == -1) return baos.size() == 0 ? null : baos.toString("UTF-8");
            if (b == '\n') {
                byte[] arr = baos.toByteArray();
                int len = (prev == '\r' && arr.length > 0) ? arr.length - 1 : arr.length;
                return new String(arr, 0, len, StandardCharsets.UTF_8);
            }
            baos.write(b);
            prev = b;
        }
        return baos.toString("UTF-8");
    }

    private static Map<String, String> parseQuery(String q) {
        Map<String, String> map = new HashMap<>();
        if (q == null || q.isEmpty()) return map;
        for (String pair : q.split("&")) {
            int eq = pair.indexOf('=');
            if (eq > 0) {
                try {
                    String k = URLDecoder.decode(pair.substring(0, eq), "UTF-8");
                    String v = URLDecoder.decode(pair.substring(eq + 1), "UTF-8");
                    map.put(k, v);
                } catch (Exception ignored) {}
            }
        }
        return map;
    }

    private static String extractCookie(String cookieHeader, String key) {
        if (cookieHeader == null) return null;
        for (String part : cookieHeader.split(";")) {
            String p = part.trim();
            if (p.startsWith(key + "=")) return p.substring(key.length() + 1).trim();
        }
        return null;
    }

    private static void sendText(OutputStream out, int code, String reason, String contentType, String body, String setCookie) throws IOException {
        byte[] bytes = body.getBytes(StandardCharsets.UTF_8);
        StringBuilder sb = new StringBuilder();
        sb.append("HTTP/1.1 ").append(code).append(' ').append(reason).append("\r\n");
        sb.append("Content-Type: ").append(contentType).append("\r\n");
        sb.append("Content-Length: ").append(bytes.length).append("\r\n");
        sb.append("Cache-Control: no-store\r\n");
        if (setCookie != null) sb.append("Set-Cookie: ").append(setCookie).append("\r\n");
        sb.append("Connection: close\r\n\r\n");
        out.write(sb.toString().getBytes(StandardCharsets.UTF_8));
        out.write(bytes);
        out.flush();
    }

    private static String jsonEsc(String s) {
        if (s == null) return "";
        return s.replace("\\", "\\\\").replace("\"", "\\\"").replace("\n", " ").replace("\r", "");
    }

    static String fmtSize(long b) {
        if (b >= 1073741824L) return String.format(Locale.US, "%.2f GB", b / 1073741824.0);
        if (b >= 1048576L) return String.format(Locale.US, "%.1f MB", b / 1048576.0);
        return Math.max(1L, b / 1024L) + " KB";
    }

    private static void safeClose(Socket s) {
        try { s.close(); } catch (Exception ignored) {}
    }
}
