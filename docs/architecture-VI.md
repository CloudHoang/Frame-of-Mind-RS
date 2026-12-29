# Kiến trúc hệ thống — Frame of Mind RS

[English](architecture.md) | **Tiếng Việt**

Tài liệu này mô tả kiến trúc bản **Standalone Rust + Embedded Preact Docker** (`frame-of-mind-rs`), thay thế hoàn toàn mô hình Python + Home Assistant / HACS trước đây.

---

## 1. Tổng quan kiến trúc

Toàn bộ ứng dụng được biên dịch thành **một file binary Rust tĩnh duy nhất** (liên kết với `musl` trong Docker Alpine) và nhúng sẵn Web UI đã build (`web/dist/`) bằng `rust-embed`.

```mermaid
flowchart LR
    Browser["Web UI (Preact + TS)\nSSE + REST API"] <--> Axum["Axum HTTP Server\n(src/web/)"]
    Axum <--> Manager["AppManager\nMulti-TV & Scheduler\n(src/manager/)"]
    Manager --> Selection["Selection Engine\n6-step + Lunar\n(src/core/)"]
    Manager --> Weather["Weather Client\nOpen-Meteo / OWM\n(src/weather/)"]
    Manager --> Catalog["Catalog & Personal\nRemote / Local / 4K\n(src/catalog/)"]
    Manager --> TV["Samsung Frame Driver\nWSS:8002 + D2D + SSDP + WoL\n(src/tv/)"]
    Manager --> Notify["Notifications\nTelegram Bot / Webhook\n(src/notify/)"]
    Manager <--> Storage[("Atomic JSON Storage\n/data/")]
```

### Đặc điểm thiết kế cốt lõi

- **Không cần database ngoài**: Mọi cấu hình và trạng thái lưu dạng JSON thuần trong `DATA_DIR` (`/data`), ghi theo cơ chế **atomic** (ghi ra `.tmp` → `fsync()` → `rename()`) để tránh hỏng dữ liệu khi thiết bị như Android Box / Raspberry Pi bị mất điện đột ngột.
- **Không cần Home Assistant**: Trực tiếp nói chuyện với Samsung The Frame qua WebSocket bảo mật (`WSS:8002`), kênh D2D TCP/TLS để truyền ảnh 4K, SSDP multicast để quét TV trên LAN, và gói tin Magic Packet cho Wake-on-LAN.
- **Tối ưu tài nguyên cho ARM64**: Profile release bật `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `strip = true`, `panic = "abort"`, giúp image Alpine cuối cùng chỉ khoảng `15–25 MB` và RAM tiêu thụ nền `~10–20 MB`.

---

## 2. Cấu trúc các module (`src/`)

| Module | Vai trò |
|---|---|
| `src/main.rs` | Khởi tạo logging (`RUST_LOG`), đọc `DATA_DIR` và `PORT`, khởi chạy `AppManager`, tác vụ nền và Axum HTTP server |
| `src/config.rs` | Quản lý `GlobalConfig` (`/data/config.json`), đường dẫn `DataPaths`, và hàm ghi/đọc JSON/binary atomic |
| `src/models.rs` | Định nghĩa hằng số (`TV_KEEP = 8`, `CACHE_KEEP = 24`, `THUMB_KEEP = 400`, `THUMB_WIDTH = 480`, `RECENT_COUNT = 12`) và các struct `TvConfig`, `TvState`, `PowerSchedule`, `Artwork` |
| `src/core/` | Logic thuần không phụ thuộc I/O: thuật toán chọn tranh (`selection.rs`), lịch Âm Việt Nam & Lễ Phục Sinh (`lunar.rs`), ánh xạ thời tiết (`forecast.rs`), phân tích màu CIELAB/K-Means++ (`colors.rs`) |
| `src/catalog/` | Tải và cache catalog từ Remote R2 hoặc thư mục local (`source.rs`); xử lý upload ảnh cá nhân Fill/Fit 4K & tạo thumbnail (`personal.rs`) |
| `src/weather/` | Lấy dự báo thời tiết từ **Open-Meteo** (mặc định, miễn phí) hoặc **OpenWeatherMap** |
| `src/tv/` | Driver Samsung The Frame (`samsung_frame.rs`) hỗ trợ Art API `v4` (2022+) và `legacy` (2018–2021), dò tìm LAN bằng SSDP (`discovery.rs`), Wake-on-LAN |
| `src/notify/` | Gửi thông báo kèm nút tương tác Telegram Bot (`telegram.rs`) và HTTP Webhook (`webhook.rs`) |
| `src/manager/` | Điều phối trạng thái nhiều TV, lịch đổi tranh hàng ngày, lịch tắt/bật nguồn, làm mới thời tiết/catalog định kỳ, retry khi TV offline |
| `src/web/` | Axum REST API, Server-Sent Events (`/api/events`), middleware xác thực Argon2/HMAC (`auth.rs`), và phục vụ SPA nhúng |

---

## 3. Thuật toán chọn tranh hàng ngày (`Choosing the day's work`) {#choosing-the-days-work}

Thuật toán chọn tranh nằm hoàn toàn trong `src/core/selection.rs` và giữ nguyên logic ngữ cảnh của Frame of Mind, mở rộng thêm dịp lễ Việt Nam và chế độ ảnh cá nhân:

1. **Lọc nguồn & nội dung**:
   - Lọc theo `catalog_mode` của từng TV (`mixed`, `personal_only`, `catalog_only`).
   - Loại bỏ tác phẩm đã bị ẩn (`hidden`), các chủ đề bị tắt (`nature`, `cityscape`, `still_life`, `people`), và các cờ nội dung chưa được bật (`nudity`, `violence`, `religious`, `mythology`).
   - Áp dụng **Selection tier**: `Curated` (`s`, `a`), `Broad` (`s`, `a`, `b`), hoặc `Everything` (`s`, `a`, `b`, `c`).
2. **Ưu tiên tranh hẹn trước & dịp lễ (Occasions)**:
   - Nếu người dùng đã chọn sẵn tranh kế tiếp (`queued`), tranh đó được ưu tiên tuyệt đối.
   - Kiểm tra xem hôm nay có trùng dịp lễ đang bật hay không:
     - **8 dịp lễ quốc tế**: `christmas`, `new_years_eve`, `easter`, `kings_day`, `independence_day`, `bastille_day`, `armistice_day`, `ww2_remembrance`.
     - **3 dịp lễ Việt Nam**: `tet` (Tết Nguyên Đán theo lịch Âm), `mid_autumn` (Trung Thu 15/8 Âm lịch), `vn_national_day` (Quốc Khánh 2/9).
   - Tranh gắn tag `occasions` chỉ xuất hiện đúng dịp lễ đó, không bao giờ xuất hiện vào ngày thường.
3. **Chống lặp (`repeat_days`)**:
   - Tránh chọn lại các tranh có trong lịch sử gần đây (`history`), trừ khi người dùng bấm *Cho phép hiển thị lại các tranh gần đây* (`forget-recent`) hoặc tập ứng viên quá ít (`< MIN_WORKS = 20`).
4. **Khớp mùa & dự báo thời tiết**:
   - Tự động tính mùa hiện tại dựa theo vĩ độ (`lat`) Bắc/Nam bán cầu.
   - Loại bỏ các tranh xung đột trực tiếp với thời tiết dự báo (ví dụ: trời `snow`/`freezing` không hiện tranh `hot`; trời `storm` không hiện tranh `calm`).
   - Tranh gắn `topical: true` chỉ được chọn khi thời tiết đó thực sự nằm trong dự báo hôm nay.
5. **Tính trọng số (Weighted Random)**:
   - Trọng số theo hạng (`s = 2.0`, `a = 1.0`, `b = 0.5`, `c = 0.25`; tranh yêu thích được nâng lên hạng `s`).
   - Nhân hệ số `MATCH_WEIGHT = 5.0` khi khớp mùa/thời tiết và `PALETTE_WEIGHT = 3.0` khi khớp bảng màu (`warm`, `cool`, `light`, `dark`).
6. **Cập nhật & dọn dẹp cache**:
   - Trên mỗi TV chỉ giữ tối đa `TV_KEEP = 8` ảnh do ứng dụng upload (xóa ảnh cũ nhất theo FIFO để không đầy bộ nhớ TV).
   - Trên ổ đĩa `/data/cache/` tự động cắt tỉa, giữ tối đa `CACHE_KEEP = 24` ảnh 4K và `THUMB_KEEP = 400` ảnh thumbnail `480px`.

---

## 4. Cấu trúc dữ liệu trên đĩa (`/data`)

```text
/data
├── config.json              # Cấu hình toàn cục: ngôn ngữ, theme, catalog_url, auth, weather, notifications
├── tvs/
│   └── <tv-uuid>.json       # Cấu hình & trạng thái riêng từng TV (IP, MAC, token, history, favorites, settings, power_schedule)
├── personal/
│   ├── catalog.json         # Metadata & màu CIELAB của ảnh cá nhân đã upload
│   ├── images/              # Ảnh cá nhân đã render chuẩn 3840×2160 JPEG
│   └── thumbs/              # Thumbnail 480px cho Web UI
└── cache/
    ├── images/              # Cache ảnh 4K tải từ catalog (tối đa 24 ảnh)
    └── thumbs/              # Cache thumbnail 480px (tối đa 400 ảnh)
```

---

## 5. Tổng quan REST API & Realtime SSE

Tất cả endpoint dưới `/api/` (trừ `/api/health` và `/api/auth/*`) được bảo vệ tự động nếu người dùng bật mật khẩu (`AUTH_PASSWORD` hoặc trong Cài đặt).

- **Hệ thống & Xác thực**:
  - `GET /api/health` — Kiểm tra tình trạng sống của container (dùng cho Docker `HEALTHCHECK`)
  - `GET /api/auth/status`, `POST /api/auth/login`, `POST /api/auth/logout`
  - `GET /api/events` — Luồng **SSE** đẩy cập nhật trạng thái TV, tiến trình đổi tranh và thời tiết về Web UI theo thời gian thực
  - `GET / PUT /api/system/config`, `GET /api/weather/search`, `POST /api/notify/test`
- **Quản lý Multi-TV & Điều khiển**:
  - `GET / POST /api/tvs`, `GET /api/tvs/discover`, `PUT / DELETE /api/tvs/{id}`
  - `POST /api/tvs/{id}/pair`, `GET /api/tvs/{id}/status`, `GET /api/tvs/{id}/state`
  - `PATCH /api/tvs/{id}/settings`
  - `POST /api/tvs/{id}/actions/{next|show|hide|favorite|unfavorite|show-next|clear-next|forget-recent|power-off|wake}`
- **Catalog, Media & Ảnh cá nhân**:
  - `GET /api/catalog`, `POST /api/catalog/refresh`
  - `GET /media/images/{file}`, `GET /media/thumbs/{file}`
  - `GET / POST /api/personal` (giới hạn upload `50 MB`), `PUT / DELETE /api/personal/{id}`
