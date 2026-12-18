<p align="center">
  <img src="../assets/brand/vidpilot-mark.svg" alt="VidPilot" width="100" />
</p>

<h1 align="center">VidPilot</h1>

<h3 align="center">Xưởng sản xuất tự động cho Shorts và video dài.</h3>

<p align="center">VidPilot tự biến tư liệu thô thành video hoàn chỉnh sẵn sàng đăng: phân tích, chọn khoảnh khắc, cắt, ghép phụ đề, tạo phong cách, xuất bản — kèm tiêu đề, mô tả và từ khóa để đăng tải. Một động cơ Rust, hai ứng dụng: <b>Windows</b> và <b>Android</b>.</p>

<p align="center">
  <a href="https://github.com/saraturned-boop/Concat/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/saraturned-boop/Concat/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Bi%C3%AAn+d%E1%BB%8Bch&labelColor=000000" alt="Trạng thái biên dịch" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/Gi%E1%BA%A5y%20ph%C3%A9p-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="Giấy phép: AGPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/N%E1%BB%81n%20t%E1%BA%A3ng-Windows%20%C2%B7%20Android-0568FD?style=flat&labelColor=212123" alt="Nền tảng: Windows và Android" />
</p>

> **Các ngôn ngữ khác:** danh sách 27 ngôn ngữ nằm ở [bản tiếng Anh](../README.md).

## VidPilot để làm gì

- **Shorts, Reels, TikTok — làm từ tư liệu dài của bạn.** Động cơ tự xem tư liệu: chép lại lời nói, tìm những khoảnh khắc mạnh nhất, giữ mọi khuôn mặt nằm trong khung nhờ đóng khung lại tự động, cắt những khoảng lặng và từ đệm, và có thể dựng theo nhịp bài hát.
- **Video dài, hoàn chỉnh tự động.** Cùng một luồng đó tạo ra video trọn vẹn: cắt, phụ đề, phong cách, xuất — tới 4K 60.
- **Gói sẵn sàng đăng kèm mỗi video.** Tiêu đề, mô tả và từ khóa được sinh sẵn đi cùng tệp hoàn chỉnh.

> [!NOTE]
> **Dự án đang ở đâu:** động cơ và dây chuyền phân tích bên dưới tất cả những điều đó đã vào vị trí (xem *Tình trạng*); dàn dựng một cú nhấp và siêu dữ liệu đăng tải được sinh tự động đang được phát triển tích cực — đó chính là lộ trình của dự án, và là hướng mà mọi thay đổi ở đây phục vụ.

## Điểm nổi bật

- 🚫 **Không watermark. Không tài khoản. Không tải lên.** Tư liệu của bạn không bao giờ rời đĩa của bạn: mọi thứ chạy trên máy của bạn, ngoại tuyến, kể cả AI.
- 🤖 **Động cơ tự dựng video.** Khoảnh khắc được tìm ra, người được theo dõi và đóng khung, khoảng lặng và từ đệm bị cắt, nhịp được bám — một cú nhấp xâu chuỗi tất cả thành video hoàn chỉnh (đang phát triển trên cả hai ứng dụng).
- 💬 **Phụ đề tự động** bằng ngôn ngữ bạn nói, có kiểu dáng và nằm trên dòng thời gian, tô sáng từng từ một.
- 🗣️ **Chuyển văn bản thành giọng nói và nhân bản giọng đọc** tại chỗ, hoặc tách giọng khỏi tạp âm bằng cách cô lập và làm sạch tiếng.
- 🧍 **Xóa phông, khóa màu, mặt nạ** — người và vật được khoét sẵn giúp bạn, ngay trên thiết bị.
- ✨ **Hơn 100 hiệu ứng, bộ lọc và chuyển cảnh, 25 hiệu ứng âm thanh**, khung hình then chốt với trình chỉnh đường cong, ramp tốc độ và đường cong tốc độ.
- ✂️ **Cắt chính xác từng khung hình:** đa tuyến, nhiều dòng thời gian, ripple, dòng thời gian nam châm, hoàn tác ở mỗi thao tác.
- 📤 **Xuất bản:** H.264, HEVC, AV1 trên bộ mã hóa của chính máy bạn, tới 4K 60 10-bit.
- 🤝 **Có thể viết kịch bản từ đầu đến cuối:** máy chủ MCP tích hợp sẵn (`concat --mcp`, [docs/MCP.md](MCP.md)) cho phép Claude và các tác nhân AI chỉnh dự án trực tiếp, cùng API JSON-RPC và CLI.

## Tình trạng

| Đã xong | Đang làm |
| --- | --- |
| Một động cơ Rust, hai ứng dụng đã phát hành (Windows, Android) — trình biên tập đầy đủ + dây chuyền phân tích tự động (bản chép lời, khoảnh khắc, người/đóng khung lại, nhịp, khoảng lặng, từ đệm) | Luồng sản xuất một cú nhấp trên cả hai giao diện |
| Các bề mặt tự động hóa: máy chủ MCP, API JSON-RPC, CLI, mẫu dự án | Tiêu đề, mô tả và từ khóa sinh tự động |
| 27 ngôn ngữ, ưu tiên cục bộ, mô hình AI ngoại tuyến | Gói đăng tải / trợ giúp tải lên |

## Biên dịch từ mã nguồn

Bạn cần Rust 1.95 trở lên (xem `rust-version` trong `src/Cargo.toml`), thư viện phát triển FFmpeg 7+, cmake và trình biên dịch C++.

```sh
cd src
cargo run -p concat          # cửa sổ ứng dụng
cargo test                    # bộ kiểm thử
```

Với Android: động cơ được biên dịch chéo bằng `scripts/ffmpeg-mobile.sh`, `scripts/sherpa-mobile.sh` và `scripts/android-libs.sh`, sau đó `android-native/build-rust.sh` và `./gradlew assembleRelease` — xem `android-native/README.md`.

Nếu bạn sửa văn bản mà giao diện hiển thị, hãy chạy `python3 scripts/locales.py` từ gốc kho lưu trữ. Chi tiết đầy đủ: [CONTRIBUTING.md](../CONTRIBUTING.md).

## Cho tác nhân AI và tập lệnh

VidPilot được xây để các tác nhân điều khiển: máy chủ MCP tích hợp sẵn (`concat --mcp` — một dòng để thiết lập, [docs/MCP.md](MCP.md)), cùng API đó phục vụ dưới dạng JSON-RPC, còn `concat-cli` lái động cơ không giao diện. `AGENTS.md` ở gốc kho lưu trữ là ngữ cảnh ràng buộc cho mọi tác nhân làm việc trong kho này.

## Ghi công và giấy phép

- VidPilot là phần mềm tự do theo **[AGPL-3.0-or-later](../LICENSE)**.
- Được xây trên **[Concat](https://github.com/jub0t/Concat)**, trình biên tập video tự do nguồn mở của [jub0t](https://github.com/jub0t) — VidPilot là một fork của nó, phân phối dưới tên và dấu riêng của mình (xem [TRADEMARK.md](../TRADEMARK.md)). Tên Concat và logo của nó thuộc về dự án Concat.
- Tên và dấu VidPilot thuộc về dự án này: một tam giác phát trên nền hình chữ V của phi công, trong `assets/brand/vidpilot-mark.svg`.
