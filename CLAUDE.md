# CLAUDE.md

Hướng dẫn cho Claude Code khi làm việc trong repo **RecMediaMiddle**: bản Windows của Middle Control (điều khiển giàn camera nhiều máy) dựng lại bằng React + Rust/Tauri, đối chiếu với bản gốc Middle Control 4.2.0 (.NET/WinUI) đã phân tích.

Áp dụng luôn [AGENTS.md](./AGENTS.md) (Karpathy guidelines: nghĩ trước, đơn giản, sửa đúng chỗ, có tiêu chí kiểm chứng) và [design-system/middle-control/MASTER.md](./design-system/middle-control/MASTER.md) khi đụng tới UI. Tài liệu, giao diện, commit message hiện có viết tiếng Việt, giữ nguyên ngôn ngữ đó.

## Cấu trúc

| Đường dẫn | Nội dung |
|---|---|
| `desktop/` | Ứng dụng Tauri 2. Mọi lệnh build/test chạy từ đây. |
| `desktop/src/` | React 19 + Vite. `main.jsx` (sidebar, điều hướng), `Cameras.jsx` (Controllers → Cameras / APC-R, Add by IP, ONVIF), `IpControls.jsx` (panel điều khiển IP theo route), `IpMotion.jsx` (tay cầm, chuỗi preset, Zoom Loop/Shake IP), `ApcrMotion.jsx` (APC-R V2 + firmware), `Shading.jsx` (ATEM Link, đồng bộ hai chiều), `Automations.jsx`, `RecordCenter.jsx`, `Views.jsx` (Live/Multi View), `camera-types.json` (14 mã loại camera dùng chung với Rust), các `*.mjs` là logic thuần có unit test. |
| `desktop/src-tauri/src/main.rs` | Khởi động Tauri, đăng ký lệnh trong `generate_handler!`, chế độ worker `--sony-probe`. |
| `desktop/src-tauri/src/studio*` | Lõi mô phỏng: 9 CAM, registry thiết bị (`studio/devices.rs`), cue (`studio/cue.rs`), recorder, VISCA panel, RTSP, video. Lưu `simulation-v1.json`. |
| `desktop/src-tauri/src/camera_probe.rs` + `camera_probe/` | Driver camera IP thật: đọc trạng thái (`camera_probe`), điều khiển (`control.rs::panel_command` phân luồng theo `(kind, route)`), Canon XC/Panasonic AW (`lens.rs`), P2, Sony SDK (`sony.rs`, `savonar.rs`), REST các hãng (`direct.rs`, `web_control.rs`), VISCA, APC-R (`apcr.rs`, `apcr_v2*`, `apcr_firmware.rs`), ATEM (`atem.rs`, `atem_link.rs`), cầu nối API Middle Control TCP 11580/11584 (`bridge.rs`). |
| `desktop/src-tauri/src/{discovery,identity,interfaces,camera_visca}.rs` | WS-Discovery ONVIF, đọc serial ONVIF + kiểm tra cùng mạng con, liệt kê card IPv4 Windows, VISCA over IP F01.5. |
| `desktop/atem.cjs`, `desktop/atem-link.cjs` | Helper Node dùng `atemSocketChild` của `atem-connection`; được đóng gói vào `resources/atem/` (xem `tauri.conf.json`). |
| `desktop/tests/` | `*.test.mjs` chạy WebView2 thật qua Playwright (`npm run test:desktop`), cần EXE debug đã build. `unit-*.test.mjs` là test Node thuần, không cần EXE. |
| `docs/` | Hướng dẫn thử máy thật từng bước (`Huong-dan-test-thiet-bi-that.md`), biên bản kiểm thử (`F01-kiem-thu-camera.md`, `F06-Middle-Updater.md`), ảnh bằng chứng, log QA. |
| `Ke-hoach-*.md`, `BA-*.md`, `Chuyen-giao-*.md` | Kế hoạch triển khai, BA và tài liệu chuyển giao. Cập nhật checkbox kế hoạch khi bàn giao. |
| `Middle-Control-Pro.html` | Demo HTML một file, deploy GitHub Pages khi đổi trên `main`. |
| `Middle-Control-4.2.0-REA-evidence.json` | Bằng chứng phân tích tĩnh bản gốc (REA). |

Bản gốc cài tại `%LOCALAPPDATA%\Programs\Middle Control` (SonySDK, CrAdapter, FFmpeg). DLL managed đã giải nén nằm ở `%TEMP%\.net\MiddleControl.App\<id>\MiddleControl.{App,Core,Runtime}.dll`, chuỗi bị mã hóa nên chỉ đọc được cấu trúc lớp/gọi hàm bằng `node node_modules/rea-agents/scripts/rea.mjs inspect-managed-members <dll> --type <FullName> --json`. Cấu hình của bản gốc ở `%LOCALAPPDATA%\MiddleThings\settings.json`. **Không** đưa DLL, firmware hay mã nguồn tham chiếu của bản gốc vào repo.

## Lệnh

Từ `desktop/` (Node 24, Rust stable, WebView2):

```powershell
npm ci
npm run tauri dev                                   # chạy thử
npm run build                                       # build React
cargo test --manifest-path src-tauri/Cargo.toml --locked
cargo fmt --manifest-path src-tauri/Cargo.toml --check
npm run test:unit                                   # test Node thuần
npm run tauri build -- --debug --bundles nsis       # EXE + bộ cài debug, cần trước test:desktop
npm run test:desktop                                # WebView2, chạy tuần tự
npm run release                                     # bộ cài phát hành, kèm node.exe; FFmpeg qua MIDDLE_FFMPEG_BUNDLE=<ffmpeg.exe>
```

Bộ cài phát hành: `scripts/prepare-runtime.mjs` chép node (và FFmpeg nếu có) vào `src-tauri/runtime/` (không commit), `tauri.release.conf.json` đóng gói thư mục đó; `runtime.rs` tìm theo thứ tự biến môi trường → bản đóng gói → PATH. Bộ cài cài cho cả máy (cần admin), tự thêm/xóa rule Windows Firewall "Middle Control (RecMedia)" cho mạng Private/Domain qua `src-tauri/windows/installer-hooks.nsh`. Phiên bản chỉ sửa ở `desktop/package.json` (`npm version`); `tauri.conf.json` và log đọc từ đó. Log ở `%LOCALAPPDATA%\studio.recmedia.middlecontrol\logs`, mức log qua `MIDDLE_LOG`.

Ký số: `scripts/sign.mjs` (signCommand của bản release) đọc `MIDDLE_SIGN_PFX`+`MIDDLE_SIGN_PASSWORD` hoặc `MIDDLE_SIGN_THUMBPRINT`; thiếu thì bỏ qua, `MIDDLE_SIGN_REQUIRED=1` để báo lỗi. CI: `.github/workflows/release-windows.yml` (tag `v*` → Release nháp kèm bộ cài, SHA256SUMS và gói symbol exe+PDB). Giải mã file crash của khách: giải nén gói symbol đúng build rồi chạy `middle-control.exe --symbolize crash-*.txt` → `crash-*.symbols.txt`.

Clippy hiện còn ba cảnh báo cũ (rtsp.rs, camera_probe.rs, studio.rs); không thêm cảnh báo mới.

## Quy ước khi thêm driver hoặc lệnh

- Lệnh điều khiển đi qua `panel_command`: kiểm tra lại liên kết CAM + phiên bản registry (`check`) trước và sau mỗi lần gửi, kiểm tra card mạng cùng mạng con (`identity::check_lan`), khóa một lệnh đang chờ mỗi thiết bị (`Busy`). Đối chiếu serial ONVIF nếu đã lưu. Không tự gửi lại lệnh ghi khi hết thời gian; trả `UNCERTAIN`.
- Giá trị ngoài miền trả `UNSUPPORTED`; viết test cho bảng mã/gói tin và chạy máy chủ giả lập trên loopback (UDP/TCP/HTTP) thay cho thiết bị thật.
- Không lưu mật khẩu trong cấu hình hay log; dùng Windows Credential Manager (`account.rs`).
- Thêm route mới: cập nhật `routes` + `paths()` trong `IpControls.jsx`, nhánh `(kind, route)` trong `control.rs`, và ghi phạm vi + cách thử trong `docs/F01-kiem-thu-camera.md`.
- Thiết bị thật chưa có: triển khai theo phân tích bản gốc, đánh dấu "thử nghiệm / chờ kiểm thử thiết bị" trong UI và kế hoạch. Chỉ đánh dấu hoàn thành phần điều khiển thật khi có bằng chứng từ máy.

## Bàn giao

Mỗi mốc: chạy các lệnh ở trên, ghi số test đạt, phiên bản build, SHA-256 bộ cài nếu có, và mục còn chờ vào `Ke-hoach-Controllers-Camera-IP.md`. Commit lên `main` theo kiểu message hiện có (câu tiếng Anh mô tả, kèm mã F/P trong ngoặc).
