# fom-tools

[English](README.md) | **Tiếng Việt**

Công cụ dòng lệnh (CLI) để kiểm tra, phân tích và xuất bản kho tác phẩm gốc cho **Frame of Mind RS** (`frame-of-mind-rs`).

```sh
uv run --project tools fom validate          # kiểm tra toàn bộ file YAML catalog theo schema
uv run --project tools fom analyze           # tự điền kích thước ảnh, checksum SHA-256 và màu sắc từ library/images
uv run --project tools fom analyze --force   # tính lại cho toàn bộ tác phẩm, kể cả tác phẩm đã có dữ liệu
uv run --project tools --extra publish fom publish            # tải ảnh mới và catalog.json lên Cloudflare R2
uv run --project tools --extra publish fom publish --dry-run  # xem trước những file sẽ được tải lên
uv run --project tools fom publish --folder ./published       # xuất bản ra thư mục cục bộ (self-host)
```

## Dùng với Cloudflare R2

`fom publish` đọc thông tin bucket và khóa xác thực từ biến môi trường:
`R2_ACCOUNT_ID`, `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY` và `R2_BUCKET`.

Lưu chúng vào file `.env` ở thư mục gốc repository (đã có trong `.gitignore`) và chạy:

```sh
uv run --env-file .env --project tools --extra publish fom publish
```

## Dùng catalog cục bộ với Docker Standalone

Nếu bạn xuất bản ra thư mục cục bộ bằng `--folder ./published`, hãy mount thư mục đó vào container trong `docker-compose.yml`:

```yaml
volumes:
  - ./data:/data
  - ./published:/catalog:ro
```

Sau đó mở Web UI → **Cài đặt hệ thống** → đổi **Catalog URL** thành `/catalog`.

> Các lệnh `fom` cần được chạy từ thư mục gốc repository, với ảnh 4K đặt tại `library/images/<id>.jpg` (thư mục này không được theo dõi bởi git). Xem thêm định dạng catalog tại [docs/catalog.md](../docs/catalog.md).
