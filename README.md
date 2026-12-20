# Truyền Tống — Truyền File Gốc 0% Nén (ĐTH ↔ ĐTH & PC ↔ ĐTH)

[![Tải cho Android (TruyenTong.apk)](https://img.shields.io/badge/T%E1%BA%A3i_cho_Android-TruyenTong.apk-34d399?style=for-the-badge&logo=android&logoColor=white)](https://github.com/LilCal1609/truyen-tong/releases/latest/download/TruyenTong.apk)
[![Tải cho Windows (TruyenTong.exe)](https://img.shields.io/badge/T%E1%BA%A3i_cho_Windows-TruyenTong.exe-06b6d4?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/LilCal1609/truyen-tong/releases/latest/download/TruyenTong.exe)
[![Mở trang tải Release](https://img.shields.io/badge/Trang_T%E1%BA%A3i-Releases_v1.1.0-1e293b?style=for-the-badge&logo=github&logoColor=white)](https://github.com/LilCal1609/truyen-tong/releases/latest)

> **Tải miễn phí (Public):** Bấm trực tiếp nút **Tải cho Android (`TruyenTong.apk`)** hoặc **Tải cho Windows (`TruyenTong.exe`)** ở trên — không cần đăng nhập GitHub, giữ nguyên **100% độ nét gốc 4K 60fps**, 0% nén, truyền thẳng qua Wi-Fi / Hotspot không tốn 4G.

## 1. Gửi Điện thoại ↔ Điện thoại (Không cần máy tính)

Hai máy dùng chung Wi-Fi (hoặc 1 máy bật **Điểm phát sóng / Hotspot** cho máy kia nối vào):

### Android ↔ Android
1. **Máy A** mở app **Truyền Tống** → bấm nút **ĐTH ↔ ĐTH** (góc trên phải) → bấm **Bật phát ĐTH ↔ ĐTH** → màn hình hiện **IP** và **4 số PIN**.
   - Nếu Máy A muốn gửi file sang Máy B: bấm **Chọn Video / Ảnh từ máy này gửi sang máy kia**.
2. **Máy B** mở app **Truyền Tống** → bấm **Tự tìm trên Wi-Fi (PC / ĐTH)** (tự dò thấy Máy A trong 2–3 giây) → nhập **4 số PIN** của Máy A → bấm **Kết nối ngay**.
3. Từ đây gửi/nhận hai chiều nguyên bản 0% nén (tự lưu thẳng vào `Downloads/TruyenTong/`).

### Android ↔ iPhone (iPhone không cần cài app)
1. **Máy Android** bấm **ĐTH ↔ ĐTH** → **Bật phát ĐTH ↔ ĐTH** → bấm **Sao chép link** (hoặc nhìn dòng `http://<IP>:8765/?pin=<PIN>`).
2. **iPhone** mở Safari, gõ đúng link đó → bấm chọn video/ảnh gửi sang Android hoặc bấm **Tải gốc** để lưu file từ Android về iPhone.

## 2. Gửi Máy tính Windows ↔ Điện thoại
- **Trên Windows:** Tải **`TruyenTong.exe`** và nháy đúp mở app (không cần cài đặt). Kéo thả video/ảnh vào cửa sổ app, chọn ổ đĩa/thư mục kho, hoặc bấm **Đẩy USB**.
- **Trên Android:** Mở app **Truyền Tống** (chung Wi-Fi) → bấm **Tự tìm trên Wi-Fi (PC / ĐTH)** → nhập 4 số **PIN** hiện trên PC → bấm **Kết nối ngay**.
- **Trên iPhone:** Quét mã QR hiện trên `TruyenTong.exe` bằng Camera → bấm **Chia sẻ → Thêm vào MH chính**.

## Tự biên dịch từ mã nguồn
- **Windows (`.exe`):** `cargo build --release`
- **Android (`.apk`):** `android\build_apk.ps1`
