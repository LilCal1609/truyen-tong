# Truyền Tống — Truyền File Gốc 0% Nén (PC ↔ Điện thoại)

[![Tải TruyenTong.exe (Windows x64)](https://img.shields.io/badge/T%E1%BA%A3i_cho_Windows-TruyenTong.exe-06b6d4?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/LilCal1609/truyen-tong/releases/latest/download/TruyenTong.exe)
[![Mở trang tải Release](https://img.shields.io/badge/Trang_T%E1%BA%A3i-Releases_v1.0.0-1e293b?style=for-the-badge&logo=github&logoColor=white)](https://github.com/LilCal1609/truyen-tong/releases/latest)

> **Lưu ý repo riêng tư:** Đăng nhập tài khoản GitHub `LilCal1609` trên trình duyệt rồi bấm nút **Tải cho Windows (TruyenTong.exe)** ở trên (hoặc bấm **Trang Tải Releases**) để tải trực tiếp file chạy mới nhất.

## Cách dùng trên Máy tính & Điện thoại (0% nén, giữ nguyên 4K 60fps)

### 1. Trên Máy tính (Windows)
- Tải **`TruyenTong.exe`** ở nút trên và nháy đúp để mở app (không cần cài đặt).
- Kéo thả video/ảnh vào cửa sổ app, chọn ổ đĩa/thư mục kho (`C:`, `D:`, `E:`...), hoặc bấm **Đẩy USB** để bắn thẳng qua cáp USB vào Album Android.

### 2. Trên Điện thoại (Android & iPhone — cài thành App không cần APK)
1. Đảm bảo điện thoại và máy tính dùng **chung Wi-Fi** (hoặc phát Hotspot từ điện thoại).
2. Mở camera điện thoại **quét mã QR** hiện trên app `TruyenTong.exe` → tự đăng nhập 1 chạm.
3. Bấm **Cài lên màn hình chính** (Android Chrome) hoặc **Chia sẻ → Thêm vào MH chính** (iPhone Safari) để ghim thành app **Truyền Tống** dùng lâu dài.
4. Bấm **Tải gốc** để lấy video 100% nguyên bản về điện thoại (hoặc **Chọn file để truyền tống** để gửi ngược lên PC).

## Tính năng chính
- **0% nén (Bit-for-Bit Streaming):** Truyền luồng nhị phân trực tiếp 64KB chunk, giữ nguyên bitrate, 60fps, 4K và tên file tiếng Việt.
- **Bảo mật nội bộ LAN:** Tự tạo mã PIN 4 số + cookie `HttpOnly` khi quét QR, không đi qua đám mây, hoạt động kể cả khi mất mạng Internet.
- **Hỗ trợ 2 chế độ:** Wi-Fi LAN (Android & iPhone) + Đẩy thẳng qua cáp USB (`ADB`) vào Album Android.
- **Tự chọn ổ đĩa / thư mục kho:** Chuyển nhanh giữa `C:`, `D:`, `E:` hoặc chọn thẳng thư mục xuất của VibeCut (`D:\VibeCut_Exports`).

## Tự biên dịch từ mã nguồn
```powershell
cargo build --release
```
File chạy đầu ra: `target/release/TruyenTong.exe`.
