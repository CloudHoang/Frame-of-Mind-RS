<p align="center">
  <img src="docs/brand/banner.svg" alt="Frame of Mind RS" width="100%" />
</p>

<p align="center">
  <a href="README.md">English</a> | <strong>Tiếng Việt</strong>
</p>

> **Standalone · Rust-powered · Single-Container Docker**
>
> Tự động chọn và hiển thị mỗi ngày một tác phẩm hội họa 4K (`3840×2160`) hoặc ảnh cá nhân lên **TV Samsung The Frame (Art Mode)** — được viết lại hoàn toàn bằng **Rust + Web UI nhúng**, chạy độc lập trong **1 Docker container siêu nhẹ (~15–25 MB)**.

> [!TIP]
> **Bạn muốn tích hợp với Home Assistant / HACS?** Hãy ủng hộ và sử dụng repository gốc **[Frame of Mind](https://github.com/fjwillemsen/frame-of-mind)** của tác giả **fjwillemsen**.

---

## Vì sao là Frame of Mind RS?

Phiên bản này được xây dựng lại từ đầu dựa trên ý tưởng và kho tác phẩm của [Frame of Mind](https://github.com/fjwillemsen/frame-of-mind), giải quyết 3 bài toán cốt lõi:

- **Chạy hoàn toàn độc lập (Standalone)**: Giao tiếp trực tiếp với Samsung The Frame qua mạng LAN (`WSS:8002` + Art Mode API), không cần cài thêm nền tảng smart-home trung gian hay token cloud.
- **Rebuild bằng Rust cho siêu nhẹ**: Một file binary tĩnh duy nhất kết hợp Preact Web UI nhúng (`~28 kB` gzipped). Docker image chỉ `~15–25 MB`, RAM chạy nền chỉ `~10–20 MB` — chạy mượt trên **Android Box Armbian (`linux/arm64`)**, **Raspberry Pi**, và server/NAS `linux/amd64`.
- **Cài đặt trong 1 phút với Docker**: Chỉ cần một lệnh `docker compose up -d`. Toàn bộ dữ liệu nằm gọn trong thư mục `/data` dưới dạng JSON ghi atomic chống hỏng file khi mất điện đột ngột.

---

## Tính năng nổi bật

- **Tương thích mọi đời Samsung The Frame**: Hỗ trợ tự động nhận diện **đời mới (2022+, Art API v4+)** và **đời cũ (2018–2021, Legacy)**, tự động quét TV trên mạng LAN qua **SSDP** hoặc nhập IP thủ công.
- **Quản lý nhiều TV (Multi-TV)**: Điều khiển nhiều TV Samsung The Frame từ cùng 1 container; mỗi TV có cài đặt, lịch sử, tranh yêu thích/ẩn, tranh hẹn trước, kiểu khung (**Modern / Classical**) và nguồn ảnh riêng, nhưng dùng chung cache 4K & thumbnail.
- **Lịch tắt/bật nguồn tự động (Power Schedule + Wake-on-LAN)**: Hẹn giờ tắt hẳn nguồn TV vào ban đêm (hoặc theo thứ trong tuần) và tự động đánh thức qua **Wake-on-LAN (MAC)** rồi quay lại Art Mode vào sáng hôm sau.
- **Thuật toán chọn tranh theo ngữ cảnh**:
  - Tự động khớp **mùa** (Bắc/Nam bán cầu), **dự báo thời tiết** (**Open-Meteo** miễn phí mặc định kèm tìm thành phố, hoặc tùy chọn **OpenWeatherMap**), ma trận xung đột thời tiết, **Selection tier** (`Curated` / `Broad` / `Everything`), bảng màu (**Warm / Cool / Light / Dark**), chủ đề (**Nature / Cityscape / Still Life / People**), bộ lọc nội dung và cửa sổ chống lặp (`repeat_days`).
  - Đầy đủ **8 dịp lễ quốc tế** + **3 dịp lễ Việt Nam** (*Tết Nguyên Đán* theo lịch Âm, *Trung Thu* theo lịch Âm, *Quốc Khánh 2/9*).
- **Upload ảnh cá nhân ngay trên Web UI**: Hỗ trợ upload tối đa `50 MB`/ảnh, chọn chế độ **Fill** (crop kín 16:9 4K) hoặc **Fit** (giữ nguyên khung kèm màu viền), tự động sinh thumbnail `480px`, phân tích màu **CIELAB / K-Means++**, gắn tags và chọn chế độ hiển thị (**Trộn chung / Chỉ ảnh cá nhân / Chỉ Catalog gốc**). *(Gợi ý: bạn có thể tải thêm nhiều tranh 4K chuẩn cho Samsung The Frame tại [reframed.gallery](https://www.reframed.gallery/).)*
- **Web UI hiện đại, thời gian thực**: Giao diện Preact + TypeScript cập nhật tức thì qua **SSE**, hỗ trợ song ngữ **Tiếng Việt / English**, **Dark / Light / System mode** và tùy chọn khóa bảo mật bằng mật khẩu (`AUTH_PASSWORD`, hash Argon2).
- **Thông báo hàng ngày tương tác**:
  - **Telegram Bot**: Gửi ảnh tác phẩm hôm nay kèm 2 nút bấm tương tác (*Đổi tranh* / *Ẩn vĩnh viễn*) ngay trên Telegram.
  - **Generic Webhook**: Gửi JSON payload (có hỗ trợ ký bí mật `webhook_secret`) để tích hợp với hệ thống tự động hóa bên ngoài.

---

## Giao diện Web UI

<p align="center">
  <img src="docs/screenshots/gallery-dark.jpg" alt="Giao diện Frame of Mind RS (Dark Mode)" width="100%" />
</p>

---

## Cài đặt nhanh với Docker Compose

Image đa kiến trúc (`linux/amd64` cho PC/NAS x86_64 và `linux/arm64` cho Armbian/Raspberry Pi) được build sẵn trên **GitHub Container Registry** — tải về chạy ngay trong vài giây, không cần biên dịch Rust trên máy.

### 1. Chạy nhanh trong 3 lệnh (không cần cài `git`)

```bash
mkdir -p frame-of-mind-rs && cd frame-of-mind-rs
curl -fsSLO https://raw.githubusercontent.com/CloudHoang/Frame-of-Mind-RS/main/docker-compose.yml
docker compose up -d
```

*(Nếu dùng `wget`: thay dòng `curl` bằng `wget -qO docker-compose.yml https://raw.githubusercontent.com/CloudHoang/Frame-of-Mind-RS/main/docker-compose.yml`.)*

Sau khi container khởi chạy, mở trình duyệt tại:

```text
http://<IP-máy-chủ>:8080
```

### 2. Cấu hình `docker-compose.yml`

```yaml
services:
  frame-of-mind-rs:
    image: ghcr.io/cloudhoang/frame-of-mind-rs:latest
    # Bỏ comment dòng dưới nếu muốn tự build từ mã nguồn trên máy:
    # build: .
    container_name: frame-of-mind-rs
    restart: unless-stopped
    # Khuyên dùng host network để SSDP quét TV trên LAN,
    # D2D TCP upload ảnh và Wake-on-LAN hoạt động ổn định nhất.
    network_mode: host
    environment:
      - TZ=Asia/Ho_Chi_Minh
      - PORT=8080
      - DATA_DIR=/data
      # Tùy chọn: đặt mật khẩu bảo vệ Web UI
      # - AUTH_PASSWORD=mat-khau-cua-ban
      - RUST_LOG=frame_of_mind_rs=info,tower_http=warn
    volumes:
      - ./data:/data
      # Tùy chọn: gắn thư mục catalog tự xuất bản (self-host)
      # - ./published:/catalog:ro
```

### 3. Biến môi trường

| Biến | Mặc định | Mô tả |
|---|---|---|
| `PORT` | `8080` | Cổng HTTP cho Web UI và REST API |
| `DATA_DIR` | `/data` | Thư mục lưu `config.json`, `tvs/*.json`, `personal/`, `cache/` |
| `TZ` | `Asia/Ho_Chi_Minh` | Múi giờ để tính giờ đổi tranh, lịch tắt/bật TV và ngày lễ |
| `AUTH_PASSWORD` | *(trống)* | Nếu đặt, tự động bật màn hình đăng nhập bảo vệ Web UI |
| `RUST_LOG` | `frame_of_mind_rs=info,tower_http=warn` | Mức log (đặt `frame_of_mind_rs=debug` để xem chi tiết gói WebSocket với TV) |

> **Lưu ý về mạng Docker**: `network_mode: host` được bật mặc định để **SSDP LAN Discovery**, kết nối **D2D TCP** upload ảnh lên TV và gói tin **Wake-on-LAN** hoạt động trực tiếp trong mạng LAN. Nếu bạn muốn dùng `bridge` mode, hãy xem [Hướng dẫn triển khai & vận hành](docs/deployment-VI.md).

---

## Ghép nối TV Samsung The Frame lần đầu

1. Bật TV Samsung The Frame và đảm bảo TV nằm **cùng mạng LAN** với thiết bị chạy Docker.
2. Mở Web UI → vào **Quản lý TV** → bấm **Quét TV trên LAN** (hoặc nhập IP thủ công, cổng `8002`, `API Mode: Auto`) → **Lưu**.
3. Bấm **Ghép nối (Pair)** → trên màn hình TV sẽ hiện hộp thoại yêu cầu cấp quyền cho *Frame of Mind RS* → dùng remote chọn **Cho phép (Allow)**.
4. Token xác thực và phiên bản Art API (`v4` hoặc `legacy`) sẽ tự động lưu vào `/data/tvs/<id>.json`.
5. *(Tùy chọn)* Nhập địa chỉ **MAC** của TV nếu bạn muốn dùng tính năng **Lịch tắt/bật nguồn (Power Schedule)** với Wake-on-LAN.

---

## Tài liệu hướng dẫn

| Tài liệu | Nội dung |
|---|---|
| [Hướng dẫn triển khai & vận hành (`docs/deployment-VI.md`)](docs/deployment-VI.md) | Cài đặt trên Armbian / Raspberry Pi / Linux, cấu hình mạng `host` vs `bridge`, Reverse Proxy, Wake-on-LAN, Telegram Bot, Webhook, sao lưu & xử lý sự cố |
| [Kiến trúc hệ thống (`docs/architecture-VI.md`)](docs/architecture-VI.md) | Kiến trúc Rust + Embedded Preact, cơ chế chọn tranh 6 bước, giao thức Samsung Art Mode, lịch chạy nền, cấu trúc `/data` và REST API |
| [Định dạng Catalog (`docs/catalog.md`)](docs/catalog.md) | Cấu trúc YAML 261 tác phẩm gốc, quy tắc gắn thẻ mùa/thời tiết/dịp lễ/nội dung |
| [Bản quyền & Nguồn ảnh (`docs/licensing.md`)](docs/licensing.md) | Trạng thái public domain, nguồn bảo tàng và giấy phép mã nguồn |
| [Công cụ quản lý Catalog (`tools/README-VI.md`)](tools/README-VI.md) | Sử dụng CLI `fom` để kiểm tra, phân tích màu và tự xuất bản catalog local/R2 |
| [Bản đồ mã nguồn (`docs/brain/README-VI.md`)](docs/brain/README-VI.md) | Bảng định tuyến nhanh các module dành cho developer & AI agent |

---

## Phát triển & Kiểm thử cục bộ

Yêu cầu: **Rust** (stable) và **Node.js 22+**.

```bash
# 1. Build Web Front-end (được nhúng vào binary Rust qua rust-embed)
cd web && npm ci && npm run build && cd ..

# 2. Chạy toàn bộ unit & integration tests
cargo test

# 3. Kiểm tra lint với Clippy
cargo clippy --all-targets -- -D warnings

# 4. Chạy trực tiếp ở chế độ phát triển
DATA_DIR=./data PORT=8080 cargo run

# 5. Build Docker multi-arch (AMD64 + ARM64 cho Armbian / Raspberry Pi)
docker buildx build --platform linux/amd64,linux/arm64 -t frame-of-mind-rs:latest .
```

## Cấu trúc thư mục

- `src/` — Backend Rust (`core/`, `catalog/`, `weather/`, `tv/`, `notify/`, `manager/`, `web/`).
- `web/` — Frontend Preact + TypeScript + Vite (nhúng tĩnh vào binary qua `rust-embed`).
- `tests/` — Bộ unit & integration tests Rust.
- `catalog/` & `tools/` — Kho metadata 261 tác phẩm gốc và CLI `fom` để tự xuất bản catalog.
- `docs/` — Toàn bộ tài liệu hướng dẫn cài đặt, kiến trúc, catalog và bản quyền.

## Ghi nhận & Nguồn gốc (Credits)

Dự án này được xây dựng dựa trên ý tưởng, thuật toán chọn tranh theo ngữ cảnh và kho metadata tác phẩm gốc của **[Frame of Mind](https://github.com/fjwillemsen/frame-of-mind)** bởi **fjwillemsen**, được viết lại hoàn toàn bằng Rust + Preact để chạy độc lập với Docker.

## Tuyên bố miễn trừ trách nhiệm về bản quyền hình ảnh

- Phần mềm này chỉ cung cấp công cụ kỹ thuật để hiển thị tác phẩm từ các nguồn catalog bên ngoài/cục bộ hoặc ảnh do người dùng tự tải lên TV Samsung The Frame.
- Mặc dù kho catalog mặc định hướng tới các tác phẩm thuộc phạm vi công cộng (public domain), quy định về bản quyền tác phẩm và bản quyền ảnh chụp/bản sao có thể khác nhau tùy theo từng quốc gia và có thể thay đổi theo thời gian.
- **Người dùng hoàn toàn tự chịu trách nhiệm** kiểm tra tình trạng bản quyền, điều khoản cấp phép và tính hợp pháp đối với mọi hình ảnh, nguồn catalog hoặc ảnh cá nhân mà mình tải về, lưu trữ, tải lên hoặc hiển thị bằng phần mềm này.
- Nhóm phát triển **Frame of Mind RS** không đưa ra bất kỳ bảo đảm pháp lý nào đối với hình ảnh và **miễn trừ mọi trách nhiệm** trước bất kỳ khiếu nại, tranh chấp hay vi phạm bản quyền nào phát sinh từ quá trình sử dụng.

## Giấy phép

- Mã nguồn: **MIT License** ([LICENSE](LICENSE))
- Metadata & mô tả catalog: **CC0 1.0** ([catalog/LICENSE](catalog/LICENSE))
