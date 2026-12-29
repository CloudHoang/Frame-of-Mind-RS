# Deployment & Operations Guide (Docker)

**English** | [Tiếng Việt](deployment-VI.md)

This guide covers installing, networking, securing, notifying, backing up, and troubleshooting **Frame of Mind RS** (`frame-of-mind-rs`) on **Armbian (ARM64 Android Boxes)**, **Raspberry Pi**, and **Linux/NAS AMD64** hosts.

---

## 1. System Requirements

- **Docker Engine** `20.10+` and **Docker Compose v2** (`docker compose`).
- The Docker host must be on the **same LAN (same subnet)** as your Samsung The Frame TV(s).
- Minimum resources:
  - RAM: `~32 MB` free (typical idle usage: `~10–20 MB`).
  - Disk: `~150–300 MB` for `/data` (24 cached 4K images + 400 thumbnails + personal photos).
  - Supported architectures: `linux/arm64` (Armbian, Raspberry Pi 3/4/5) and `linux/amd64` (PC, mini PC, x86_64 NAS).

---

## 2. Installing with Docker Compose (Recommended)

Pre-built multi-arch images (`linux/amd64` + `linux/arm64`) are published at `ghcr.io/cloudhoang/frame-of-mind-rs:latest`. Download only `docker-compose.yml` and start immediately (no `git` or Rust toolchain needed):

```bash
mkdir -p frame-of-mind-rs && cd frame-of-mind-rs
curl -fsSLO https://raw.githubusercontent.com/CloudHoang/Frame-of-Mind-RS/main/docker-compose.yml
docker compose up -d
```

Verify the container is running and `healthy`:

```bash
docker compose ps
docker compose logs -f frame-of-mind-rs
```

Open your browser at `http://<host-ip>:8080`.

### Quick Run with `docker run` (without Compose)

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

## 3. Docker Networking: `host` vs `bridge`

### `network_mode: host` (Default & Recommended)

Gives the container direct access to the host's LAN interface so three features work out of the box:
1. **SSDP LAN Discovery** (automatic Samsung TV scanning).
2. **D2D TCP/TLS Upload** (Samsung TVs open dynamic ports to receive 4K artwork transfers).
3. **Wake-on-LAN (UDP broadcast)** to wake TVs at the end of a scheduled power-off window.

If port `8080` is already taken on your host, simply change `PORT` in `docker-compose.yml` (e.g. `PORT=8090`).

### `bridge` Mode (Network Isolation / Reverse Proxy)

If you prefer not to use `network_mode: host`:
1. Remove `network_mode: host` from `docker-compose.yml`.
2. Uncomment the `ports:` mapping (`- "8080:8080"`).
3. Add your TV in the Web UI by **entering its IP address manually** instead of using SSDP scan.
4. Note: **Wake-on-LAN** broadcasts may not cross out of a Docker bridge network onto the physical LAN.

---

## 4. Security & Reverse Proxy

### Enabling Web UI Password Protection

You have two options:
- **Environment Variable**: Add `- AUTH_PASSWORD=your-strong-password` to `docker-compose.yml` and restart (`docker compose up -d`). Passwords are hashed securely with **Argon2**.
- **Web UI**: Go to **System Settings** → **Security** to enable or rotate the password directly.

### Running Behind Nginx / Caddy / Traefik (SSE Notes)

The Web UI uses **Server-Sent Events (`GET /api/events`)** for live updates. When proxying through **Nginx**, disable buffering for `/api/events` and allow `50M` request bodies for personal photo uploads:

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

## 5. Advanced Features

### 5.1. Power Schedule & Wake-on-LAN

- Open **TV Management** → edit your TV → enter its **MAC address** (`AA:BB:CC:DD:EE:FF`, found under *Settings → Support → About This TV* on Samsung TVs or your router's DHCP table).
- Enable **Power Schedule**, configure the off/on window (supports both overnight windows like `23:00` → `07:00` and same-day windows like `09:00` → `17:00`), choose active weekdays, and enable **Wake on end**.
- Ensure **Power On with Mobile** is enabled on your Samsung TV (*Settings → General → Network → Expert Settings → Power On with Mobile*).

### 5.2. Interactive Telegram Bot Notifications

1. Message [@BotFather](https://t.me/BotFather) on Telegram, run `/newbot`, and copy your **Bot Token**.
2. Get your **Chat ID** (for example via [@userinfobot](https://t.me/userinfobot) or the `getUpdates` API).
3. In the Web UI → **System Settings** → enter `Telegram Token` and `Chat ID` → click **Test**.
4. Whenever the daily artwork rotates, the bot sends the image along with two inline action buttons: **Next Artwork** and **Hide Permanently**.

### 5.3. Generic Webhook Notifications

Set `Webhook URL` (and optionally `Webhook Secret`) under **System Settings** to receive an HTTP `POST` payload whenever a TV switches to a new artwork.

### 5.4. Self-Hosting a Local Catalog (Offline / Local Folder)

To serve the 261 curated artworks from local storage (see [tools/README.md](../tools/README.md)):
1. Mount the published directory into the container in `docker-compose.yml`:
   ```yaml
   volumes:
     - ./data:/data
     - ./published:/catalog:ro
   ```
2. In **System Settings**, set **Catalog URL** to `/catalog`.

---

## 6. Updating, Backup & Restore

### Updating

```bash
docker compose pull
docker compose up -d
```

### Backup & Restore

All TV configurations, pairing tokens, history, favorites, and personal photos live under `./data`.

```bash
# Backup (excluding cache keeps the archive small)
tar --exclude='data/cache' -czf frame-of-mind-rs-backup-$(date +%F).tar.gz data/

# Restore
tar -xzf frame-of-mind-rs-backup-YYYY-MM-DD.tar.gz
docker compose restart
```

---

## 7. Troubleshooting

| Issue | Cause & Fix |
|---|---|
| **LAN Scan finds no TVs** | Make sure the TV is powered on (not unplugged) and `docker-compose.yml` uses `network_mode: host`. Across VLANs, enter the TV's static IP manually. |
| **Pairing rejected or timed out** | Watch the TV screen and click **Allow** within 30 seconds. Check *Settings → General → External Device Manager → Device Connection Manager* on the TV to clear previously denied devices. |
| **Artwork upload fails on 2022+ or 2018–2021 models** | Switch `API Mode` from `Auto` to `V4` (2022+) or `Legacy` (2018–2021). Set `RUST_LOG=frame_of_mind_rs=debug` and inspect `docker compose logs -f`. |
| **Wake-on-LAN does not wake the TV** | Verify the MAC address, enable *Power On with Mobile* on the TV, and ensure the container runs with `network_mode: host`. |
| **Rotation time or occasions are off by hours** | Check `TZ` in `docker-compose.yml` (e.g., `TZ=Asia/Ho_Chi_Minh`) and recreate with `docker compose up -d`. |
