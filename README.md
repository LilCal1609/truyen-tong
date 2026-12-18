# Truyền Tống — Truyền File Gốc 0% Nén (PC ↔ Điện thoại)

[![Tải cho Android (TruyenTong.apk)](https://img.shields.io/badge/T%E1%BA%A3i_cho_Android-TruyenTong.apk-34d399?style=for-the-badge&logo=android&logoColor=white)](https://github.com/LilCal1609/truyen-tong/releases/latest/download/TruyenTong.apk)
[![Tải cho Windows (TruyenTong.exe)](https://img.shields.io/badge/T%E1%BA%A3i_cho_Windows-TruyenTong.exe-06b6d4?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/LilCal1609/truyen-tong/releases/latest/download/TruyenTong.exe)
[![Mở trang tải Release](https://img.shields.io/badge/Trang_T%E1%BA%A3i-Releases_v1.0.0-1e293b?style=for-the-badge&logo=github&logoColor=white)](https://github.com/LilCal1609/truyen-tong/releases/latest)

> **Tải nhanh (Repo riêng tư):** Đăng nhập GitHub `LilCal1609` trên điện thoại hoặc máy tính rồi bấm đúng nút **Tải cho Android (`TruyenTong.apk`)** hoặc **Tải cho Windows (`TruyenTong.exe`)** ở trên.

## Cách dùng (0% nén, giữ nguyên 4K 60fps)

### 1. Trên Điện thoại Android (`TruyenTong.apk`)
1. Bấm nút **Tải cho Android (`TruyenTong.apk`)** ở trên → mở file `.apk` vừa tải để cài đặt (cho phép "Cài đặt từ nguồn không xác định" nếu Android hỏi).
2. Mở app **Truyền Tống** trên điện thoại (chung Wi-Fi với máy tính) → bấm **Tự tìm Máy tính trên Wi-Fi** (tự quét ra IP PC trong 2–3 giây), nhập 4 số **PIN** hiện trên PC rồi bấm **Kết nối ngay**.
3. **Tải video từ PC về điện thoại:** Bấm **Tải gốc** → Android DownloadManager tải chạy nền nguyên bản 0% nén vào `Downloads/TruyenTong/`.
4. **Gửi video/ảnh từ điện thoại lên PC:** Bấm **Chọn file để truyền tống** → chọn nhiều file cùng lúc bằng trình chọn tệp gốc (`ACTION_OPEN_DOCUMENT`, không bị nén lại).

### 2. Trên Máy tính Windows (`TruyenTong.exe`)
- Tải **`TruyenTong.exe`** và nháy đúp mở app (không cần cài đặt).
- Kéo thả video/ảnh vào cửa sổ app, chọn ổ đĩa/thư mục kho (`C:`, `D:`, `E:`...), hoặc bấm **Đẩy USB** để bắn thẳng qua cáp USB vào Album Android.

### 3. Trên iPhone (iOS)
- Quét mã QR hiện trên app `TruyenTong.exe` bằng Camera → bấm **Chia sẻ → Thêm vào MH chính** để ghim thành app toàn màn hình.

## Tự biên dịch từ mã nguồn
- **Windows (`.exe`):** `cargo build --release`
- **Android (`.apk`):** `android\build_apk.bat`
