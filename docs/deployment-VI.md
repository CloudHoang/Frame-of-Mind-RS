# Hướng dẫn triển khai & vận hành (Docker)

[English](deployment.md) | **Tiếng Việt**

Tài liệu này hướng dẫn chi tiết cách cài đặt, cấu hình mạng, bảo mật, thông báo và xử lý sự cố cho **Frame of Mind RS** (`frame-of-mind-rs`) trên **Armbian (Android Box ARM64)**, **Raspberry Pi**, và **Linux/NAS AMD64**.

---

## 1. Yêu cầu hệ thống

- **Docker Engine** `20.10+` và **Docker Compose v2** (`docker compose`).
- Thiết bị chạy Docker nằm **cùng mạng LAN (cùng subnet)** với TV Samsung The Frame.
- Tài nguyên tối thiểu:
  - RAM: `~32 MB` trống (thực tế chạy nền `~10–20 MB`).
  - Dung lượng đĩa: `~150–300 MB` cho thư mục `/data` (cache 24 ảnh 4K + 400 thumbnail + ảnh cá nhân).
  - Kiến trúc hỗ trợ: `linux/arm64` (Armbian, Raspberry Pi 3/4/5) và `linux/amd64` (PC, mini PC, NAS x86_64).

---

## 2. Cài đặt bằng Docker Compose (Khuyên dùng)

Image đa kiến trúc build sẵn (`linux/amd64` + `linux/arm64`) được phát hành tại `ghcr.io/cloudhoang/frame-of-mind-rs:latest`. Chỉ cần tải đúng file `docker-compose.yml` về là chạy ngay (không cần cài `git` hay biên dịch Rust):

```bash
mkdir -p frame-of-mind-rs && cd frame-of-mind-rs
curl -fsSLO https://raw.githubusercontent.com/CloudHoang/Frame-of-Mind-RS/main/docker-compose.yml
docker compose up -d
```

Kiểm tra container đang chạy khỏe mạnh (`healthy`):

```bash
docker compose ps
docker compose logs -f frame-of-mind-rs
```

Mở trình duyệt truy cập: `http://<IP-thiết-bị>:8080`.

### Chạy nhanh bằng `docker run` (không dùng Compose)

```bash
docker run -d \
  --name frame-of-mind-rs \
  --restart unless-stopped \
  --network host \
  -e TZ=Asia/Ho_Chi_Minh \
  -e PORT=8080 \
  -e DATA_DIR=/data \
  -v "$(pwd)/data:/data" \
  ghcr.io/cloudhoang/frame-of-mind-rs:latest
```

---

## 3. Cấu hình mạng: `host` vs `bridge`

### Chế độ `network_mode: host` (Mặc định & Khuyên dùng)

Cho phép container dùng trực tiếp card mạng LAN của máy chủ, nhờ đó 3 tính năng hoạt động trơn tru không cần mở cổng phức tạp:
1. **SSDP LAN Discovery** (quét tự động TV Samsung trên mạng).
2. **D2D TCP/TLS Upload** (Samsung TV mở cổng động để nhận file ảnh 4K).
3. **Wake-on-LAN (UDP broadcast)** để đánh thức TV khi hết khung giờ tắt nguồn.

Nếu máy chủ của bạn đã có dịch vụ khác chiếm cổng `8080`, chỉ cần đổi biến `PORT` trong `docker-compose.yml` (ví dụ `PORT=8090`).

### Chế độ `bridge` (Khi cần cô lập mạng hoặc chạy sau Reverse Proxy)

Nếu bạn không muốn dùng `network_mode: host`:
1. Xóa dòng `network_mode: host` trong `docker-compose.yml`.
2. Bỏ comment phần `ports:` (`- "8080:8080"`).
3. Trong Web UI, thêm TV bằng cách **nhập IP thủ công** thay vì dùng nút Quét SSDP.
4. Lưu ý: **Wake-on-LAN** có thể không gửi được gói broadcast ra ngoài LAN nếu chạy trong bridge network.

---

## 4. Cấu hình bảo mật & Reverse Proxy

### Bật mật khẩu bảo vệ Web UI

Bạn có 2 cách:
- **Cách 1 (Biến môi trường)**: Thêm `- AUTH_PASSWORD=mat-khau-manh` vào `docker-compose.yml` rồi khởi động lại container (`docker compose up -d`). Mật khẩu sẽ được băm an toàn bằng **Argon2**.
- **Cách 2 (Trên Web UI)**: Vào **Cài đặt hệ thống** → mục **Bảo mật** để bật/đổi mật khẩu trực tiếp.

### Chạy sau Nginx / Caddy / Traefik (Lưu ý SSE)

Web UI sử dụng **Server-Sent Events (`GET /api/events`)** để cập nhật trạng thái TV theo thời gian thực. Nếu đặt sau **Nginx**, hãy tắt buffering cho đường dẫn SSE và nâng giới hạn upload lên `50M` (cho tính năng upload ảnh cá nhân):

```nginx
server {
    listen 80;
    server_name frame.example.local;

    client_max_body_size 50M;

    location /api/events {
        proxy_pass http://127.0.0.1:8080;
        proxy_http_version 1.1;
        proxy_set_header Connection '';
        proxy_buffering off;
        proxy_cache off;
        chunked_transfer_encoding off;
        proxy_read_timeout 24h;
    }

    location / {
        proxy_pass http://127.0.0.1:8080;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
    }
}
```

---

## 5. Cấu hình các tính năng nâng cao

### 5.1. Lịch tắt/bật nguồn TV (Power Schedule + Wake-on-LAN)

- Mở **Quản lý TV** → chỉnh sửa TV → nhập **địa chỉ MAC** (dạng `AA:BB:CC:DD:EE:FF`, xem trong *Settings → Support → About This TV* trên Samsung TV hoặc bảng DHCP của router).
- Bật **Lịch tắt nguồn**, chọn khung giờ (hỗ trợ cả qua đêm như `23:00` → `07:00` và trong ngày như `09:00` → `17:00`), chọn các thứ trong tuần và bật **Tự đánh thức khi hết giờ**.
- Đảm bảo trên TV Samsung đã bật tùy chọn **Power On with Mobile** (*Settings → General → Network → Expert Settings → Power On with Mobile*).

### 5.2. Thông báo Telegram Bot (Tương tác 2 chiều)

1. Nhắn cho [@BotFather](https://t.me/BotFather) trên Telegram, gõ `/newbot` để tạo bot và lấy **Bot Token**.
2. Lấy **Chat ID** của bạn (có thể dùng [@userinfobot](https://t.me/userinfobot) hoặc gửi tin nhắn cho bot rồi xem `getUpdates`).
3. Trên Web UI → **Cài đặt hệ thống** → nhập `Telegram Token` và `Chat ID` → bấm **Gửi thử**.
4. Hàng ngày khi đổi tranh, bot sẽ gửi ảnh kèm 2 nút bấm trực tiếp trên Telegram: **Đổi tranh khác** và **Ẩn vĩnh viễn**.

### 5.3. Thông báo Webhook

Nhập `Webhook URL` (và tùy chọn `Webhook Secret`) trong **Cài đặt hệ thống** để nhận HTTP `POST` mỗi khi TV đổi sang tác phẩm mới.

### 5.4. Tự host Catalog cục bộ (Offline / Local Folder)

Nếu bạn muốn tự xuất bản bộ 261 tác phẩm gốc lên ổ đĩa cục bộ (xem [tools/README-VI.md](../tools/README-VI.md)):
1. Mount thư mục đã xuất bản vào container trong `docker-compose.yml`:
   ```yaml
   volumes:
     - ./data:/data
     - ./published:/catalog:ro
   ```
2. Trong **Cài đặt hệ thống**, đổi **Catalog URL** thành `/catalog`.

---

## 6. Cập nhật, Sao lưu & Khôi phục

### Cập nhật phiên bản mới

```bash
docker compose pull
docker compose up -d
```

### Sao lưu & Khôi phục

Toàn bộ cấu hình TV, token ghép nối, lịch sử, ảnh yêu thích và ảnh cá nhân đều nằm trong thư mục `./data`.

```bash
# Sao lưu (có thể bỏ qua thư mục cache để nhẹ hơn)
tar --exclude='data/cache' -czf frame-of-mind-rs-backup-$(date +%F).tar.gz data/

# Khôi phục
tar -xzf frame-of-mind-rs-backup-YYYY-MM-DD.tar.gz
docker compose restart
```

---

## 7. Xử lý sự cố (Troubleshooting)

| Vấn đề | Nguyên nhân & Cách khắc phục |
|---|---|
| **Không tìm thấy TV khi bấm Quét LAN** | Đảm bảo TV đang bật (không bị rút điện) và `docker-compose.yml` dùng `network_mode: host`. Nếu khác VLAN, hãy nhập IP tĩnh của TV thủ công. |
| **Ghép nối (Pair) bị từ chối hoặc timeout** | Kiểm tra màn hình TV để bấm **Allow** trong vòng 30 giây. Vào *Settings → General → External Device Manager → Device Connection Manager* trên TV để xóa các thiết bị cũ bị từ chối. |
| **Upload ảnh thất bại trên TV đời 2022+ hoặc 2018–2021** | Thử đổi `API Mode` từ `Auto` sang `V4` (TV 2022+) hoặc `Legacy` (TV 2018–2021). Bật `RUST_LOG=frame_of_mind_rs=debug` và xem `docker compose logs -f`. |
| **Wake-on-LAN không bật được TV** | Kiểm tra lại địa chỉ MAC, bật *Power On with Mobile* trên TV, và xác nhận container đang chạy ở `network_mode: host`. |
| **Giờ đổi tranh hoặc ngày lễ bị lệch** | Kiểm tra biến môi trường `TZ=Asia/Ho_Chi_Minh` trong `docker-compose.yml` rồi chạy lại `docker compose up -d`. |
