# Changelog

[English](CHANGELOG.md) | **Tiếng Việt**

## [0.1.3] - 2027-01-02

### Fixed
- Cho phép các thao tác đổi tranh chủ động (*Tác phẩm tiếp theo*, *Hiển thị ngay*, *Ẩn*, nút Telegram) đẩy tranh lên TV ngay lập tức khi TV đang online (VD: đang ở Art Mode) kể cả khi đang nằm trong khung giờ lịch tắt, thay vì bị kẹt ở trạng thái `Đang chờ TV bật...`. Đổi tranh tự động nền vẫn tôn trọng khung giờ tắt.
- Cập nhật nhãn badge thành `Trong khung giờ tắt theo lịch` để rõ ràng và không mâu thuẫn với trạng thái `TV: Art Mode`.

## [0.1.2] - 2027-01-02

### Changed
- Nâng cấp toàn bộ GitHub Actions (`actions/checkout@v7`, `actions/setup-node@v7` và các Docker actions) lên phiên bản hỗ trợ Node.js 24, loại bỏ cảnh báo Node.js 20 deprecated.

## [0.1.1] - 2027-01-02

### Added
- **Hiển thị trạng thái TV trực tiếp trên Dashboard**: Thêm badge trạng thái TV ở góc trên bên phải (*Art Mode*, *Đang bật*, *Tắt theo lịch*, *Đang tắt*), tự động cập nhật mỗi 30 giây, đồng bộ qua SSE và bấm trực tiếp để làm mới.
- **Nhiều khung giờ tắt/bật TV trong 1 ngày**: Hỗ trợ tạo nhiều khung giờ tắt hẳn / bật lại Art Mode khác nhau trong cùng một ngày (VD: giờ đi làm và ban đêm) với tên tùy chọn, nút bật/tắt từng khung giờ, chọn ngày áp dụng và tùy chọn tự đánh thức WoL (`wake_on_end`) riêng biệt. Tương thích ngược hoàn toàn với cấu hình cũ.

### Fixed
- Chỉ tắt nguồn TV theo lịch khi TV đang ở chế độ Art Mode và đứng yên liên tục ít nhất 1 phút, tránh tắt nhầm khi đang xem TV hoặc thao tác đổi tranh.

## [0.1.0] - 2026-12-29

Phiên bản phát hành đầu tiên của **Frame of Mind RS** (package `frame-of-mind-rs`) — viết lại hoàn toàn bằng **Rust + Embedded Preact Web UI**, chạy độc lập trong 1 Docker container cho **Armbian (`linux/arm64`)** và **`linux/amd64`**, không phụ thuộc vào Home Assistant.

### Added
- **Single static Rust binary + Embedded Web UI**: Preact/TypeScript SPA nhúng qua `rust-embed` (`~28 kB` gzipped), Docker image `~15–25 MB`, RAM chạy nền `~10–20 MB`.
- **Direct LAN Samsung The Frame Driver**: Kết nối trực tiếp qua `WSS:8002`, tự nhận diện Art API `v4` (2022+) và `legacy` (2018–2021), upload D2D TCP/TLS và quét TV tự động qua SSDP.
- **Multi-TV Management**: Quản lý nhiều TV trong cùng 1 container với cài đặt, lịch sử, yêu thích/ẩn, tranh hẹn trước, kiểu khung (`Modern` / `Classical`) và chế độ catalog (`Mixed` / `PersonalOnly` / `CatalogOnly`) riêng biệt; dùng chung cache 4K & thumbnail.
- **Power Schedule & Wake-on-LAN**: Hẹn giờ tắt hẳn nguồn TV theo khung giờ/thứ trong tuần và tự động đánh thức qua WoL (MAC) + khôi phục Art Mode.
- **Context-Aware Selection Engine**: Thuật toán chọn tranh 6 bước theo mùa, thời tiết, bảng màu, chủ đề, bộ lọc nội dung, chống lặp và **8 dịp lễ quốc tế + 3 dịp lễ Việt Nam** (*Tết Nguyên Đán*, *Trung Thu*, *Quốc Khánh 2/9*).
- **Weather Providers**: Tích hợp sẵn **Open-Meteo** (miễn phí, không cần API key, hỗ trợ tìm kiếm thành phố) và tùy chọn **OpenWeatherMap**.
- **Personal Photos**: Upload ảnh cá nhân tối đa 50 MB ngay trên Web UI với chế độ **Fill / Fit** chuẩn `3840×2160`, thumbnail `480px`, tự động phân tích màu **CIELAB / K-Means++** và gắn tags.
- **Notifications**: Hỗ trợ **Telegram Bot** (gửi ảnh kèm nút bấm tương tác *Đổi tranh* / *Ẩn vĩnh viễn*) và **Generic Webhook** (hỗ trợ `webhook_secret`).
- **Security & UX**: Tùy chọn mật khẩu đăng nhập (`AUTH_PASSWORD` hoặc trong Cài đặt, hash Argon2), cập nhật realtime qua SSE, song ngữ Việt / Anh, Dark / Light / System mode, lưu trữ JSON atomic trong `/data`.
- **Docker & CI**: Multi-arch `Dockerfile`, `docker-compose.yml`, và GitHub Actions workflow `.github/workflows/build.yml`.
