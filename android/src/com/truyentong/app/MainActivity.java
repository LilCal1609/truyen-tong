package com.truyentong.app;

import android.app.Activity;
import android.app.DownloadManager;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Environment;
import android.text.InputType;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.view.Window;
import android.webkit.CookieManager;
import android.webkit.DownloadListener;
import android.webkit.URLUtil;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;

import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.net.HttpURLConnection;
import java.net.Inet4Address;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.net.NetworkInterface;
import java.net.Socket;
import java.net.URL;
import java.net.URLDecoder;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicReference;

public class MainActivity extends Activity {
    private static final String PREFS = "truyentong_prefs";
    private static final String KEY_IP = "pc_ip";
    private static final String KEY_PORT = "pc_port";
    private static final String KEY_PIN = "pc_pin";
    private static final int REQ_PICK_FILES = 1001;
    private static final int REQ_HOST_PICK_FILES = 1002;

    private static final int COL_BG = 0xFF0B0E14;
    private static final int COL_PANEL = 0xFF131823;
    private static final int COL_CARD = 0xFF19202E;
    private static final int COL_BORDER = 0xFF252E42;
    private static final int COL_ACCENT = 0xFF22D3EE;
    private static final int COL_TEXT = 0xFFEEF2F8;
    private static final int COL_MUTED = 0xFF8B96AD;
    private static final int COL_OK = 0xFF34D399;
    private static final int COL_ERR = 0xFFF87171;

    private WebView webView;
    private ScrollView connectPanel;
    private ScrollView hostPanel;
    private TextView headerSub;
    private TextView statusText;
    private EditText ipInput;
    private EditText portInput;
    private EditText pinInput;
    private Button scanBtn;
    private Button hostToggleBtn;
    private Button hostPickBtn;
    private Button hostCopyBtn;
    private TextView hostAddrText;
    private TextView hostPinText;
    private TextView hostStatusText;
    private TextView hostFilesText;
    private PhoneHostServer hostServer;
    private ValueCallback<Uri[]> fileUploadCallback;
    private volatile boolean scanning = false;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        Window win = getWindow();
        win.setStatusBarColor(COL_PANEL);
        if (Build.VERSION.SDK_INT >= 26) {
            win.setNavigationBarColor(COL_BG);
        }

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(COL_BG);
        root.setFitsSystemWindows(true);

        // 1. Native Top Bar
        LinearLayout topBar = new LinearLayout(this);
        topBar.setOrientation(LinearLayout.HORIZONTAL);
        topBar.setBackgroundColor(COL_PANEL);
        topBar.setGravity(Gravity.CENTER_VERTICAL);
        topBar.setPadding(dp(14), dp(10), dp(12), dp(10));

        LinearLayout titleCol = new LinearLayout(this);
        titleCol.setOrientation(LinearLayout.VERTICAL);
        LinearLayout.LayoutParams titleLp = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        titleCol.setLayoutParams(titleLp);

        TextView titleTv = new TextView(this);
        titleTv.setText("Truyền Tống • 0% Nén");
        titleTv.setTextColor(COL_TEXT);
        titleTv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 15);
        titleTv.setTypeface(null, Typeface.BOLD);

        headerSub = new TextView(this);
        headerSub.setText("Chưa kết nối máy tính");
        headerSub.setTextColor(COL_MUTED);
        headerSub.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11.5f);

        titleCol.addView(titleTv);
        titleCol.addView(headerSub);
        topBar.addView(titleCol);

        Button hostTabBtn = makeBtn("ĐTH ↔ ĐTH", false);
        hostTabBtn.setOnClickListener(v -> showHostPanel());
        LinearLayout.LayoutParams btnLp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.WRAP_CONTENT, dp(34));
        btnLp.setMargins(dp(6), 0, 0, 0);
        topBar.addView(hostTabBtn, btnLp);

        Button switchBtn = makeBtn("Kết nối", false);
        switchBtn.setOnClickListener(v -> {
            if (connectPanel.getVisibility() == View.VISIBLE && webView.getUrl() != null) {
                showWebView();
            } else {
                showConnectPanel("Nhập IP & PIN trên PC hoặc Điện thoại phát, hoặc bấm Tự tìm trên Wi-Fi.", false);
            }
        });
        topBar.addView(switchBtn, btnLp);

        root.addView(topBar, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT));

        View divider = new View(this);
        divider.setBackgroundColor(COL_BORDER);
        root.addView(divider, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, dp(1)));

        // 2. Content Container (WebView + Native Connect Panel)
        FrameLayout content = new FrameLayout(this);
        root.addView(content, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, 0, 1f));

        webView = buildWebView();
        content.addView(webView, new FrameLayout.LayoutParams(FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT));

        connectPanel = buildConnectPanel();
        content.addView(connectPanel, new FrameLayout.LayoutParams(FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT));

        hostPanel = buildHostPanel();
        hostPanel.setVisibility(View.GONE);
        content.addView(hostPanel, new FrameLayout.LayoutParams(FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT));

        setContentView(root);

        SharedPreferences sp = getSharedPreferences(PREFS, MODE_PRIVATE);
        String savedIp = sp.getString(KEY_IP, "");
        String savedPort = sp.getString(KEY_PORT, "8765");
        String savedPin = sp.getString(KEY_PIN, "");

        ipInput.setText(savedIp);
        portInput.setText(savedPort);
        pinInput.setText(savedPin);

        if (!savedIp.isEmpty()) {
            connectTo(savedIp, savedPort, savedPin);
        } else {
            showConnectPanel("Mở TruyenTong.exe trên PC, sau đó bấm Tự tìm Máy tính trên Wi-Fi.", false);
            startAutoScan();
        }
    }

    private WebView buildWebView() {
        WebView wv = new WebView(this);
        wv.setBackgroundColor(COL_BG);
        WebSettings ws = wv.getSettings();
        ws.setJavaScriptEnabled(true);
        ws.setDomStorageEnabled(true);
        ws.setAllowFileAccess(true);
        ws.setAllowContentAccess(true);
        ws.setLoadWithOverviewMode(true);
        ws.setUseWideViewPort(true);
        ws.setCacheMode(WebSettings.LOAD_NO_CACHE);
        if (Build.VERSION.SDK_INT >= 21) {
            ws.setMixedContentMode(WebSettings.MIXED_CONTENT_ALWAYS_ALLOW);
        }

        CookieManager cm = CookieManager.getInstance();
        cm.setAcceptCookie(true);
        if (Build.VERSION.SDK_INT >= 21) {
            cm.setAcceptThirdPartyCookies(wv, true);
        }

        wv.setWebViewClient(new WebViewClient() {
            @Override
            public void onPageFinished(WebView view, String url) {
                super.onPageFinished(view, url);
                CookieManager.getInstance().flush();
            }

            @Override
            public void onReceivedError(WebView view, WebResourceRequest request, WebResourceError error) {
                if (request != null && request.isForMainFrame()) {
                    String ip = ipInput.getText().toString().trim();
                    String port = portInput.getText().toString().trim();
                    showConnectPanel(
                        "Không kết nối được tới " + ip + ":" + port +
                        ". Hãy mở TruyenTong.exe trên máy tính (chung Wi-Fi) rồi bấm Tự tìm hoặc Kết nối lại.",
                        true
                    );
                }
            }
        });

        // Native multi-file picker (ACTION_OPEN_DOCUMENT -> 100% raw unmodified bytes!)
        wv.setWebChromeClient(new WebChromeClient() {
            @Override
            public boolean onShowFileChooser(WebView webView, ValueCallback<Uri[]> filePathCallback, FileChooserParams fileChooserParams) {
                if (fileUploadCallback != null) {
                    fileUploadCallback.onReceiveValue(null);
                }
                fileUploadCallback = filePathCallback;
                Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                intent.addCategory(Intent.CATEGORY_OPENABLE);
                intent.setType("*/*");
                intent.putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true);
                try {
                    startActivityForResult(Intent.createChooser(intent, "Chọn Video / Ảnh gốc (0% nén)"), REQ_PICK_FILES);
                } catch (Exception e) {
                    fileUploadCallback = null;
                    Toast.makeText(MainActivity.this, "Không mở được trình chọn tệp", Toast.LENGTH_SHORT).show();
                    return false;
                }
                return true;
            }
        });

        // Native Android DownloadManager (0% compression, background safe, saves to Downloads/TruyenTong/)
        wv.setDownloadListener(new DownloadListener() {
            @Override
            public void onDownloadStart(String url, String userAgent, String contentDisposition, String mimeType, long contentLength) {
                try {
                    String filename = extractFilename(url, contentDisposition, mimeType);
                    DownloadManager.Request req = new DownloadManager.Request(Uri.parse(url));
                    String cookies = CookieManager.getInstance().getCookie(url);
                    if (cookies != null && !cookies.isEmpty()) {
                        req.addRequestHeader("Cookie", cookies);
                    }
                    req.setTitle(filename);
                    req.setDescription("Đang tải bản gốc 0% nén từ Truyền Tống");
                    req.setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED);
                    req.setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS, "TruyenTong/" + filename);
                    req.allowScanningByMediaScanner();

                    DownloadManager dm = (DownloadManager) getSystemService(Context.DOWNLOAD_SERVICE);
                    if (dm != null) {
                        dm.enqueue(req);
                        Toast.makeText(MainActivity.this, "Đang tải gốc (0% nén): " + filename + " → Downloads/TruyenTong", Toast.LENGTH_LONG).show();
                    }
                } catch (Exception e) {
                    Toast.makeText(MainActivity.this, "Lỗi tải file: " + e.getMessage(), Toast.LENGTH_LONG).show();
                }
            }
        });

        return wv;
    }

    private ScrollView buildConnectPanel() {
        ScrollView sv = new ScrollView(this);
        sv.setBackgroundColor(COL_BG);
        sv.setFillViewport(true);

        LinearLayout outer = new LinearLayout(this);
        outer.setOrientation(LinearLayout.VERTICAL);
        outer.setPadding(dp(20), dp(22), dp(20), dp(24));

        LinearLayout card = new LinearLayout(this);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setBackground(roundRect(COL_PANEL, COL_BORDER, dp(16), dp(1)));
        card.setPadding(dp(18), dp(20), dp(18), dp(20));

        TextView heading = new TextView(this);
        heading.setText("Kết nối PC hoặc Điện thoại khác");
        heading.setTextColor(COL_TEXT);
        heading.setTextSize(TypedValue.COMPLEX_UNIT_SP, 18);
        heading.setTypeface(null, Typeface.BOLD);
        card.addView(heading);

        statusText = new TextView(this);
        statusText.setTextColor(COL_MUTED);
        statusText.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        statusText.setPadding(0, dp(6), 0, dp(14));
        card.addView(statusText);

        scanBtn = makeBtn("Tự tìm trên Wi-Fi (PC / ĐTH)", true);
        scanBtn.setOnClickListener(v -> startAutoScan());
        LinearLayout.LayoutParams fullLp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, dp(46));
        fullLp.setMargins(0, 0, 0, dp(16));
        card.addView(scanBtn, fullLp);

        card.addView(makeLabel("Địa chỉ IP (xem trên PC hoặc Điện thoại đang bật ĐTH ↔ ĐTH)"));
        ipInput = makeInput("Ví dụ: 192.168.1.12", InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI);
        card.addView(ipInput, inputLp());

        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.HORIZONTAL);

        LinearLayout colPort = new LinearLayout(this);
        colPort.setOrientation(LinearLayout.VERTICAL);
        colPort.addView(makeLabel("Cổng"));
        portInput = makeInput("8765", InputType.TYPE_CLASS_NUMBER);
        colPort.addView(portInput, inputLp());
        LinearLayout.LayoutParams c1 = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        c1.setMargins(0, 0, dp(8), 0);
        row.addView(colPort, c1);

        LinearLayout colPin = new LinearLayout(this);
        colPin.setOrientation(LinearLayout.VERTICAL);
        colPin.addView(makeLabel("Mã PIN (4 số)"));
        pinInput = makeInput("Ví dụ: 1104", InputType.TYPE_CLASS_NUMBER);
        colPin.addView(pinInput, inputLp());
        LinearLayout.LayoutParams c2 = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1.3f);
        row.addView(colPin, c2);

        card.addView(row);

        Button connectBtn = makeBtn("Kết nối ngay", false);
        connectBtn.setBackground(roundRect(0xFF1E3A5F, COL_ACCENT, dp(11), dp(1)));
        connectBtn.setTextColor(COL_ACCENT);
        connectBtn.setOnClickListener(v -> connectToSavedOrInputs());
        LinearLayout.LayoutParams connLp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, dp(46));
        connLp.setMargins(0, dp(10), 0, 0);
        card.addView(connectBtn, connLp);

        TextView note = new TextView(this);
        note.setText("• Hai máy dùng chung Wi-Fi (hoặc 1 máy bật Điểm phát sóng / Hotspot cho máy kia kết nối).\n• Muốn gửi ĐTH ↔ ĐTH không cần máy tính: bấm nút ĐTH ↔ ĐTH ở góc trên phải.\n• Video tải về lưu thẳng vào Downloads/TruyenTong/ với 100% độ nét gốc.");
        note.setTextColor(COL_MUTED);
        note.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        note.setPadding(0, dp(14), 0, 0);
        card.addView(note);

        outer.addView(card, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT));
        sv.addView(outer);
        return sv;
    }

    private ScrollView buildHostPanel() {
        ScrollView sv = new ScrollView(this);
        sv.setBackgroundColor(COL_BG);
        sv.setFillViewport(true);

        LinearLayout outer = new LinearLayout(this);
        outer.setOrientation(LinearLayout.VERTICAL);
        outer.setPadding(dp(20), dp(20), dp(20), dp(24));

        LinearLayout card = new LinearLayout(this);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setBackground(roundRect(COL_PANEL, COL_BORDER, dp(16), dp(1)));
        card.setPadding(dp(18), dp(20), dp(18), dp(20));

        TextView heading = new TextView(this);
        heading.setText("Truyền Điện thoại ↔ Điện thoại");
        heading.setTextColor(COL_TEXT);
        heading.setTextSize(TypedValue.COMPLEX_UNIT_SP, 18);
        heading.setTypeface(null, Typeface.BOLD);
        card.addView(heading);

        hostStatusText = new TextView(this);
        hostStatusText.setText("Bật phát trên máy này để điện thoại khác (Android hoặc iPhone) kết nối trực tiếp qua Wi-Fi / Hotspot, truyền video gốc 0% nén.");
        hostStatusText.setTextColor(COL_MUTED);
        hostStatusText.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        hostStatusText.setPadding(0, dp(6), 0, dp(14));
        card.addView(hostStatusText);

        hostToggleBtn = makeBtn("Bật phát ĐTH ↔ ĐTH", true);
        hostToggleBtn.setOnClickListener(v -> toggleHostServer());
        LinearLayout.LayoutParams fullLp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, dp(46));
        fullLp.setMargins(0, 0, 0, dp(14));
        card.addView(hostToggleBtn, fullLp);

        LinearLayout infoBox = new LinearLayout(this);
        infoBox.setOrientation(LinearLayout.VERTICAL);
        infoBox.setBackground(roundRect(COL_BG, COL_BORDER, dp(12), dp(1)));
        infoBox.setPadding(dp(14), dp(12), dp(14), dp(12));

        hostAddrText = new TextView(this);
        hostAddrText.setText("Địa chỉ: Chưa bật");
        hostAddrText.setTextColor(COL_TEXT);
        hostAddrText.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13.5f);
        infoBox.addView(hostAddrText);

        hostPinText = new TextView(this);
        hostPinText.setText("PIN: ----");
        hostPinText.setTextColor(COL_ACCENT);
        hostPinText.setTextSize(TypedValue.COMPLEX_UNIT_SP, 26);
        hostPinText.setTypeface(null, Typeface.BOLD);
        hostPinText.setPadding(0, dp(6), 0, dp(6));
        infoBox.addView(hostPinText);

        hostCopyBtn = makeBtn("Sao chép link mở nhanh (cho iPhone / Safari)", false);
        hostCopyBtn.setEnabled(false);
        hostCopyBtn.setOnClickListener(v -> copyHostUrl());
        infoBox.addView(hostCopyBtn, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, dp(40)));

        LinearLayout.LayoutParams boxLp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        boxLp.setMargins(0, 0, 0, dp(12));
        card.addView(infoBox, boxLp);

        hostPickBtn = makeBtn("Chọn Video / Ảnh từ máy này gửi sang máy kia", false);
        hostPickBtn.setBackground(roundRect(0xFF1E3A5F, COL_ACCENT, dp(11), dp(1)));
        hostPickBtn.setTextColor(COL_ACCENT);
        hostPickBtn.setEnabled(false);
        hostPickBtn.setOnClickListener(v -> pickHostOutgoingFiles());
        card.addView(hostPickBtn, fullLp);

        hostFilesText = new TextView(this);
        hostFilesText.setText("• Máy Android kia: mở app Truyền Tống → bấm Tự tìm trên Wi-Fi → nhập 4 số PIN.\n• iPhone: mở Safari gõ đúng link http://<IP>:8765/?pin=<PIN> (không cần cài app).\n• File nhận được tự lưu thẳng vào Downloads/TruyenTong/.");
        hostFilesText.setTextColor(COL_MUTED);
        hostFilesText.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12.5f);
        card.addView(hostFilesText);

        outer.addView(card, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT));
        sv.addView(outer);
        return sv;
    }

    private void showHostPanel() {
        webView.setVisibility(View.GONE);
        connectPanel.setVisibility(View.GONE);
        hostPanel.setVisibility(View.VISIBLE);
        refreshHostUi();
    }

    private void toggleHostServer() {
        if (hostServer != null && hostServer.isRunning()) {
            hostServer.stop();
            hostServer = null;
            headerSub.setText("Đã tắt phát ĐTH ↔ ĐTH");
            refreshHostUi();
            return;
        }
        try {
            PhoneHostServer srv = new PhoneHostServer(this, 8765, new PhoneHostServer.Listener() {
                @Override
                public void onFilesChanged(List<PhoneHostServer.SharedItem> items) {
                    runOnUiThread(() -> renderHostFiles(items));
                }

                @Override
                public void onLog(String msg) {
                    runOnUiThread(() -> {
                        hostStatusText.setText(msg);
                        hostStatusText.setTextColor(COL_OK);
                    });
                }
            });
            srv.start();
            hostServer = srv;
            String ip = detectPrimaryLocalIp();
            headerSub.setText("Đang phát " + ip + ":8765 • PIN " + srv.getPin());
            refreshHostUi();
        } catch (Exception e) {
            hostStatusText.setText("Không bật được máy phát (cổng 8765): " + e.getMessage());
            hostStatusText.setTextColor(COL_ERR);
        }
    }

    private void refreshHostUi() {
        boolean on = hostServer != null && hostServer.isRunning();
        if (on) {
            String ip = detectPrimaryLocalIp();
            String url = "http://" + ip + ":" + hostServer.getPort() + "/?pin=" + hostServer.getPin();
            hostToggleBtn.setText("Tắt phát ĐTH ↔ ĐTH");
            hostToggleBtn.setBackground(roundRect(0xFF4A1D24, COL_ERR, dp(11), dp(1)));
            hostToggleBtn.setTextColor(COL_ERR);
            hostAddrText.setText("IP máy này: " + ip + "  •  Cổng: " + hostServer.getPort() + "\nLink trình duyệt / iPhone:\n" + url);
            hostPinText.setText("PIN: " + hostServer.getPin());
            hostCopyBtn.setEnabled(true);
            hostPickBtn.setEnabled(true);
            renderHostFiles(hostServer.getItems());
        } else {
            hostToggleBtn.setText("Bật phát ĐTH ↔ ĐTH");
            hostToggleBtn.setBackground(roundRect(COL_ACCENT, COL_ACCENT, dp(11), 0));
            hostToggleBtn.setTextColor(0xFF061019);
            hostAddrText.setText("Địa chỉ: Chưa bật");
            hostPinText.setText("PIN: ----");
            hostCopyBtn.setEnabled(false);
            hostPickBtn.setEnabled(false);
        }
    }

    private void renderHostFiles(List<PhoneHostServer.SharedItem> items) {
        if (items == null || items.isEmpty()) {
            hostFilesText.setText("Chưa có file nào. Bấm nút Chọn Video / Ảnh ở trên để gửi sang máy kia, hoặc gửi từ máy kia qua đây!");
            return;
        }
        StringBuilder sb = new StringBuilder("Danh sách file đang truyền (" + items.size() + "):\n");
        for (PhoneHostServer.SharedItem it : items) {
            sb.append(it.incoming ? "↓ [Đã nhận] " : "↑ [Đang chia sẻ] ")
              .append(it.name)
              .append(" (").append(PhoneHostServer.fmtSize(it.size)).append(")\n");
        }
        hostFilesText.setText(sb.toString().trim());
    }

    private void copyHostUrl() {
        if (hostServer == null || !hostServer.isRunning()) return;
        String url = "http://" + detectPrimaryLocalIp() + ":" + hostServer.getPort() + "/?pin=" + hostServer.getPin();
        ClipboardManager cb = (ClipboardManager) getSystemService(Context.CLIPBOARD_SERVICE);
        if (cb != null) {
            cb.setPrimaryClip(ClipData.newPlainText("TruyenTong", url));
            Toast.makeText(this, "Đã copy link: " + url, Toast.LENGTH_SHORT).show();
        }
    }

    private void pickHostOutgoingFiles() {
        Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
        intent.addCategory(Intent.CATEGORY_OPENABLE);
        intent.setType("*/*");
        intent.putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true);
        try {
            startActivityForResult(Intent.createChooser(intent, "Chọn Video / Ảnh gốc gửi sang máy kia"), REQ_HOST_PICK_FILES);
        } catch (Exception e) {
            Toast.makeText(this, "Không mở được trình chọn tệp", Toast.LENGTH_SHORT).show();
        }
    }

    private String detectPrimaryLocalIp() {
        List<String> ips = detectOwnLocalIps();
        for (String ip : ips) {
            if (ip.startsWith("192.168.")) return ip;
        }
        return ips.isEmpty() ? "192.168.43.1" : ips.get(0);
    }

    private List<String> detectOwnLocalIps() {
        List<String> out = new ArrayList<>();
        try {
            for (NetworkInterface nif : Collections.list(NetworkInterface.getNetworkInterfaces())) {
                if (!nif.isUp() || nif.isLoopback()) continue;
                for (InetAddress addr : Collections.list(nif.getInetAddresses())) {
                    if (addr instanceof Inet4Address && !addr.isLoopbackAddress()) {
                        String ip = addr.getHostAddress();
                        if (ip != null && (ip.startsWith("192.168.") || ip.startsWith("10.") || ip.startsWith("172."))) {
                            if (!out.contains(ip)) out.add(ip);
                        }
                    }
                }
            }
        } catch (Exception ignored) {}
        return out;
    }

    private void connectToSavedOrInputs() {
        String ip = ipInput.getText().toString().trim();
        String port = portInput.getText().toString().trim();
        String pin = pinInput.getText().toString().trim();
        if (port.isEmpty()) port = "8765";
        if (ip.isEmpty()) {
            showConnectPanel("Chưa có IP Máy tính — hãy bấm Tự tìm Máy tính trên Wi-Fi hoặc gõ IP.", true);
            return;
        }
        connectTo(ip, port, pin);
    }

    private void connectTo(String ip, String port, String pin) {
        SharedPreferences.Editor ed = getSharedPreferences(PREFS, MODE_PRIVATE).edit();
        ed.putString(KEY_IP, ip);
        ed.putString(KEY_PORT, port);
        ed.putString(KEY_PIN, pin);
        ed.apply();

        headerSub.setText(ip + ":" + port + " • Wi-Fi LAN");
        String url = "http://" + ip + ":" + port + "/";
        if (pin != null && !pin.isEmpty()) {
            url += "?pin=" + Uri.encode(pin);
        }
        showWebView();
        webView.loadUrl(url);
    }

    private void showWebView() {
        connectPanel.setVisibility(View.GONE);
        if (hostPanel != null) hostPanel.setVisibility(View.GONE);
        webView.setVisibility(View.VISIBLE);
    }

    private void showConnectPanel(String msg, boolean isErr) {
        statusText.setText(msg);
        statusText.setTextColor(isErr ? COL_ERR : COL_MUTED);
        webView.setVisibility(View.GONE);
        if (hostPanel != null) hostPanel.setVisibility(View.GONE);
        connectPanel.setVisibility(View.VISIBLE);
    }

    private void startAutoScan() {
        if (scanning) return;
        scanning = true;
        String portStr = portInput.getText().toString().trim();
        final int port = portStr.isEmpty() ? 8765 : safeParseInt(portStr, 8765);

        runOnUiThread(() -> {
            scanBtn.setEnabled(false);
            scanBtn.setText("Đang quét Wi-Fi tìm PC / ĐTH...");
            statusText.setTextColor(COL_ACCENT);
            statusText.setText("Đang tìm Truyền Tống (PC hoặc Điện thoại phát) trên Wi-Fi (2–3 giây)...");
        });

        new Thread(() -> {
            String foundIp = scanSubnetForServer(port);
            scanning = false;
            runOnUiThread(() -> {
                scanBtn.setEnabled(true);
                scanBtn.setText("Tự tìm trên Wi-Fi (PC / ĐTH)");
                if (foundIp != null) {
                    ipInput.setText(foundIp);
                    statusText.setTextColor(COL_OK);
                    statusText.setText("Đã tìm thấy máy phát: " + foundIp + ":" + port + "! Nhập 4 số PIN rồi bấm Kết nối ngay.");
                    String pin = pinInput.getText().toString().trim();
                    if (pin.length() == 4) {
                        connectTo(foundIp, String.valueOf(port), pin);
                    }
                } else {
                    statusText.setTextColor(COL_ERR);
                    statusText.setText("Chưa tìm thấy PC hay Điện thoại phát nào trên Wi-Fi. Hãy mở TruyenTong.exe trên PC hoặc bật ĐTH ↔ ĐTH trên máy kia.");
                }
            });
        }).start();
    }

    private String scanSubnetForServer(int port) {
        List<String> ownIps = detectOwnLocalIps();
        List<String> prefixes = detectLocalSubnets();
        if (prefixes.isEmpty()) {
            prefixes.add("192.168.1.");
        }
        AtomicReference<String> found = new AtomicReference<>(null);
        ExecutorService pool = Executors.newFixedThreadPool(24);
        for (String prefix : prefixes) {
            for (int i = 1; i <= 254; i++) {
                final String host = prefix + i;
                if (ownIps.contains(host)) continue;
                pool.submit(() -> {
                    if (found.get() != null) return;
                    if (probeTruyenTong(host, port)) {
                        found.compareAndSet(null, host);
                    }
                });
            }
        }
        pool.shutdown();
        try {
            pool.awaitTermination(5, TimeUnit.SECONDS);
        } catch (InterruptedException ignored) {}
        pool.shutdownNow();
        return found.get();
    }

    private boolean probeTruyenTong(String host, int port) {
        try (Socket sock = new Socket()) {
            sock.connect(new InetSocketAddress(host, port), 240);
        } catch (Exception e) {
            return false;
        }
        HttpURLConnection conn = null;
        try {
            URL u = new URL("http://" + host + ":" + port + "/manifest.webmanifest");
            conn = (HttpURLConnection) u.openConnection();
            conn.setConnectTimeout(450);
            conn.setReadTimeout(450);
            if (conn.getResponseCode() == 200) {
                try (BufferedReader br = new BufferedReader(new InputStreamReader(conn.getInputStream()))) {
                    StringBuilder sb = new StringBuilder();
                    String line;
                    while ((line = br.readLine()) != null) sb.append(line);
                    return sb.toString().contains("Truy");
                }
            }
        } catch (Exception ignored) {
        } finally {
            if (conn != null) conn.disconnect();
        }
        return false;
    }

    private List<String> detectLocalSubnets() {
        List<String> out = new ArrayList<>();
        try {
            for (NetworkInterface nif : Collections.list(NetworkInterface.getNetworkInterfaces())) {
                if (!nif.isUp() || nif.isLoopback()) continue;
                for (InetAddress addr : Collections.list(nif.getInetAddresses())) {
                    if (addr instanceof Inet4Address && !addr.isLoopbackAddress()) {
                        String ip = addr.getHostAddress();
                        if (ip != null && (ip.startsWith("192.168.") || ip.startsWith("10.") || ip.startsWith("172."))) {
                            int lastDot = ip.lastIndexOf('.');
                            if (lastDot > 0) {
                                String prefix = ip.substring(0, lastDot + 1);
                                if (!out.contains(prefix)) out.add(prefix);
                            }
                        }
                    }
                }
            }
        } catch (Exception ignored) {}
        return out;
    }

    private String extractFilename(String url, String contentDisposition, String mimeType) {
        if (contentDisposition != null) {
            int utf8Idx = contentDisposition.indexOf("filename*=UTF-8''");
            if (utf8Idx >= 0) {
                String enc = contentDisposition.substring(utf8Idx + 17).trim();
                int semi = enc.indexOf(';');
                if (semi >= 0) enc = enc.substring(0, semi);
                try {
                    String decoded = URLDecoder.decode(enc, "UTF-8");
                    if (!decoded.isEmpty()) return sanitizeLocalName(decoded);
                } catch (Exception ignored) {}
            }
        }
        int slash = url.lastIndexOf('/');
        if (slash >= 0 && slash + 1 < url.length()) {
            String seg = url.substring(slash + 1);
            int q = seg.indexOf('?');
            if (q >= 0) seg = seg.substring(0, q);
            try {
                String decoded = URLDecoder.decode(seg, "UTF-8");
                if (!decoded.isEmpty()) return sanitizeLocalName(decoded);
            } catch (Exception ignored) {}
        }
        return sanitizeLocalName(URLUtil.guessFileName(url, contentDisposition, mimeType));
    }

    private String sanitizeLocalName(String name) {
        if (name == null || name.trim().isEmpty()) return "truyentong_file.bin";
        return name.replace('/', '_').replace('\\', '_').replace(':', '_').trim();
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode == REQ_PICK_FILES && fileUploadCallback != null) {
            Uri[] results = null;
            if (resultCode == RESULT_OK && data != null) {
                ClipData clip = data.getClipData();
                if (clip != null && clip.getItemCount() > 0) {
                    results = new Uri[clip.getItemCount()];
                    for (int i = 0; i < clip.getItemCount(); i++) {
                        results[i] = clip.getItemAt(i).getUri();
                    }
                } else if (data.getData() != null) {
                    results = new Uri[]{ data.getData() };
                }
            }
            fileUploadCallback.onReceiveValue(results);
            fileUploadCallback = null;
        } else if (requestCode == REQ_HOST_PICK_FILES && resultCode == RESULT_OK && data != null && hostServer != null) {
            ClipData clip = data.getClipData();
            if (clip != null && clip.getItemCount() > 0) {
                for (int i = 0; i < clip.getItemCount(); i++) {
                    hostServer.addOutgoingUri(clip.getItemAt(i).getUri());
                }
            } else if (data.getData() != null) {
                hostServer.addOutgoingUri(data.getData());
            }
        }
    }

    @Override
    protected void onDestroy() {
        if (hostServer != null) {
            hostServer.stop();
            hostServer = null;
        }
        super.onDestroy();
    }

    @Override
    public void onBackPressed() {
        if (connectPanel.getVisibility() == View.VISIBLE && webView.getUrl() != null) {
            showWebView();
        } else if (webView.canGoBack()) {
            webView.goBack();
        } else {
            super.onBackPressed();
        }
    }

    private TextView makeLabel(String txt) {
        TextView tv = new TextView(this);
        tv.setText(txt);
        tv.setTextColor(COL_MUTED);
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        tv.setPadding(0, dp(4), 0, dp(5));
        return tv;
    }

    private EditText makeInput(String hint, int inputType) {
        EditText et = new EditText(this);
        et.setHint(hint);
        et.setHintTextColor(0xFF56627A);
        et.setTextColor(COL_TEXT);
        et.setTextSize(TypedValue.COMPLEX_UNIT_SP, 15);
        et.setInputType(inputType);
        et.setSingleLine(true);
        et.setBackground(roundRect(COL_BG, COL_BORDER, dp(10), dp(1)));
        et.setPadding(dp(12), dp(10), dp(12), dp(10));
        return et;
    }

    private LinearLayout.LayoutParams inputLp() {
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, dp(44));
        lp.setMargins(0, 0, 0, dp(10));
        return lp;
    }

    private Button makeBtn(String label, boolean primary) {
        Button b = new Button(this);
        b.setText(label);
        b.setAllCaps(false);
        b.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13.5f);
        b.setTypeface(null, Typeface.BOLD);
        b.setPadding(dp(12), 0, dp(12), 0);
        if (primary) {
            b.setBackground(roundRect(COL_ACCENT, COL_ACCENT, dp(11), 0));
            b.setTextColor(0xFF061019);
        } else {
            b.setBackground(roundRect(COL_CARD, COL_BORDER, dp(10), dp(1)));
            b.setTextColor(COL_TEXT);
        }
        return b;
    }

    private GradientDrawable roundRect(int fill, int stroke, int radius, int strokeW) {
        GradientDrawable d = new GradientDrawable();
        d.setColor(fill);
        d.setCornerRadius(radius);
        if (strokeW > 0) d.setStroke(strokeW, stroke);
        return d;
    }

    private int dp(int v) {
        return Math.round(v * getResources().getDisplayMetrics().density);
    }

    private int safeParseInt(String s, int def) {
        try { return Integer.parseInt(s); } catch (Exception e) { return def; }
    }
}
