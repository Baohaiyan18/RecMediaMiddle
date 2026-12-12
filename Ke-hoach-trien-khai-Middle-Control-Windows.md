# Kế hoạch triển khai Middle Control cho Windows

**Mục tiêu bàn giao** là một bản desktop Windows đóng gói bằng Tauri, có giao diện React và lõi điều khiển Rust. Đội vận hành phải dùng được bản này trong một buổi quay từ gán camera, cân hình, phân công operator đến xuất hình, ghi nhóm và phục hồi khi thiết bị mất kết nối.

**Căn cứ lập kế hoạch** gồm [tài liệu bàn giao kỹ thuật](./Chuyen-giao-Middle-Control-Windows-Rust-React-Tauri.md), [BA Windows với ma trận chức năng, ca nghiệm thu và wireframe](./BA-Middle-Control-Windows-Pro.md) và [hồ sơ phân tích bản 4.2.0](./Middle-Control-4.2.0-REA-evidence.json). Các mã F, P, AT, UI và WF dưới đây giữ nguyên nghĩa trong BA. Lịch, phân công, cấu trúc dữ liệu và cách tổ chức kiểm thử là đề xuất để đội dự án lập backlog. Trạng thái đầu kỳ là thiết kế. Việc hoàn thành từng dòng cần bằng chứng trên bản build cụ thể.

## Tiến độ kiểm chứng · 12/12/2026

- [x] **Đợt 0, ngày 2–4.** Commit `95be85d` dựng React/Tauri/Rust từ clone sạch trên máy phát triển Windows x64. Cài phụ thuộc theo lockfile, build React, chạy 3 test Rust, đóng gói NSIS debug và chạy test WebView2 trên ứng dụng độc lập đều đạt. Overview đọc snapshot Rust và gửi WB tới hai CAM mô phỏng với độ trễ chọn được.
- [x] **Đợt 0, ngày 5–8, trên mô phỏng.** Test Rust đảo thứ tự hai phản hồi, gửi bản tin trùng, sai phiên, sai CAM, WB ngoài miền và lệnh thứ hai đang chờ. Test desktop gửi 3200 K tới CAM 1 rồi chọn CAM 2. CAM 1 xác nhận 3200 K và CAM 2 giữ 5600 K. Reload khi lệnh 4300 K đang chờ, ngắt rồi nối CAM 1, phản hồi phiên cũ được ghi vào đúng giao dịch và CAM 1 giữ 3200 K. Đóng rồi mở Monitor lấy lại đúng trạng thái từ lõi.
- [x] **Đợt 0, phần thử hiển thị hai cửa sổ.** Một SharedWorker tạo nguồn 640 × 360 ở nhịp mục tiêu 25 FPS, mỗi cửa sổ giữ tối đa một bitmap đang xử lý. Đóng Monitor thì Overview tiếp tục nhận frame. Test cửa sổ hẹp với DPR giả lập 1 / 1,5 / 2 đều thấy frame tiếp tục và canvas vừa chiều rộng. Trên payload của bộ cài `a0ee3ac`, lần kiểm DPR ghi Overview/Monitor cùng 25 FPS, frame đầu 55/39 ms và bộ đếm rơi 0 tại thời điểm lấy mẫu.
- [x] **Đợt 1, UI-01 trên mô phỏng.** Build `a0ee3ac` hiển thị hai camera cùng model Studio Sim, tên Toàn cảnh/Cận cảnh, số CAM, glyph dự phòng và trạng thái chữ. Test chọn CAM 2 bằng Enter, ngắt/nối CAM 2, click về CAM 1 và kiểm lệnh theo đích. Đã chạy cả từ file thực thi trích từ bộ cài cùng WebView2Loader.dll.
- [x] **Đợt 1, phần tài liệu F06.** Có [quy trình cập nhật APC-R và mẫu biên bản theo serial](./docs/F06-Middle-Updater.md).
- [x] **Đợt 0, CPU/GPU và thời gian chuyển bitmap của nguồn mô phỏng.** Ryzen 7 7735HS, Radeon Graphics driver 32.0.21045.20006, debug x64, SHA-256 EXE `16bb88e8344203fbfb25041500af8787a1b9078fa2847b4a2cd55f76ed91ee5d`. Chạy `node --test tests/media-bench.mjs` từ desktop với PowerShell 7. Mỗi cấu hình làm nóng 2 s rồi lấy 8 mẫu GPU cách nhau 1 s. CPU tính theo toàn bộ CPU logic cho tiến trình ứng dụng và WebView2. GPU lấy engine bận nhất sau khi cộng các PID trên cùng engine. Nghỉ / một / hai cửa sổ lần lượt dùng CPU 0,05 / 0,83 / 1,51%; GPU trung bình 0 / 2,32 / 2,05%. Mỗi đích nhận 238–250 bitmap. P95 chuẩn bị bitmap 0,30 ms; chuyển đến handler 0,30 ms (một cửa sổ), 0,40 / 1,40 ms (hai cửa sổ); gọi drawImage 0,10 ms. Các số đo bao gồm lập lịch phần mềm. Thời gian hoàn tất GPU và lượng byte sao chép vật lý cần trace GPU riêng. [Số liệu theo lượt](./docs/media-probe-2026-12-12.jsonl). Trạng thái đã đo, chờ PO duyệt ngưỡng.
- [x] **Đợt 0, đối chứng sao chép pixel có đọc lại.** `node --test tests/pixel-copy.mjs` thay đổi màu mỗi frame, chờ `VideoFrame.copyTo` xuất RGBA rồi sao chép tiếp giữa hai buffer CPU và đối chiếu pixel. Bỏ 20 frame đầu, đo 120 frame × 921.600 byte. Xuất RGBA có median 1,70 ms và p95 2,30 ms. Sao chép buffer CPU có median 0,0188 ms và p95 0,0375 ms (16 lượt mỗi phép đo). Giữ ImageBitmap cho đường hiển thị tương tác; chỉ xuất RGBA khi consumer cần đọc pixel. [Số thô](./docs/media-rgba-2026-12-12.json).
- [x] **Đợt 0, thử pipeline giải mã 1/4/9 nguồn cục bộ.** Chạy `node --test tests/decoded-probe.mjs` từ desktop. Harness tạo clip VP8 có bộ đếm 640 × 360, 25 FPS, dùng 1/4/9 VideoDecoder độc lập nhận cùng clip, vẽ từng luồng lên canvas WebView2. Cấu hình tương ứng đo 24,91 / 25,05 / 25,07 FPS mỗi ô, CPU 1,01 / 1,06 / 1,49%, GPU 0,79 / 2,65 / 4,82%; bộ đếm nghẽn hàng đợi và lỗi decoder bằng 0. Chọn WebView2 cho bản thử tiếp theo với fixture VP8. [Số liệu mỗi decoder](./docs/media-decode-2026-12-12.jsonl). Native playout, RTSP/SRT và tải tổ hợp với output/REC cần ca riêng.
- [ ] **Đợt 0 còn mở.** Windows chỉ nhận một màn hình 1920 × 1080. Cần màn thứ hai với DPI khác để kiểm di chuyển cửa sổ thật. Quyết định decoder cho profile camera và quyền phân phối cần feed/SDK của lab. Cần danh mục model/firmware, quyền SDK, máy tham chiếu và quyết định của PO. Ca cài đặt trên máy Windows sạch ở mục 8 vẫn chờ máy kiểm thử.
- [ ] **Nghiệm thu thiết bị.** F01–F09 và AT-P01–AT-P09 còn mở. F06 cần cập nhật thật và kiểm lại trên đúng serial. Mẫu di trú 4.2.0, firmware và endpoint của lab cần được cung cấp cho các ca tương ứng.

**Môi trường và cách chạy lại.** Windows build 26300 x64, WebView2 159.0.4402.55, Node 24.22.1, npm 11.19.1, Rust 1.100.1 (GNU x64), GCC 16.2.0 WinLibs x64 UCRT, Tauri 2.13.0. Lần chạy GNU đặt `RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu` và thêm thư mục bin của Cargo/WinLibs vào PATH. Chạy các lệnh trong [README](./README.md) từ `desktop/`. [Test Desktop](./desktop/tests/overview.test.mjs) mở WebView2 thật và [test Rust](./desktop/src-tauri/src/studio.rs) kiểm trạng thái trước/sau từng lệnh. Linker GNU báo cảnh báo trùng manifest khi gộp tài nguyên Windows. Bộ cài debug của `a0ee3ac` có SHA-256 `3b24fde63b0f125e0f1dd8b2305dd29cde59c17f60928b39f2a30e56fdd09c49`.

### Kết quả đợt 1 trên bàn thử mô phỏng

| Mục đã kiểm | Thao tác và kết quả |
|---|---|
| [x] F01 · camera | Hai adapter mô phỏng có serial, endpoint, CAM, profile iris/WB. Quét, thử sai mã ghép, ghép đúng CAM IP, chỉnh và đọc lại iris ở hai đường IP/ATEM. Đổi binding hủy lệnh cũ; sau khi mở ứng dụng mới, binding khớp cấu hình đã lưu. |
| [x] F02 · APC-R | Mô phỏng cấu hình USB chọn pan/tilt/roll và giới hạn tốc độ. Test từng trục, nhả, ngắt LAN và tháo riêng gimbal. Tháo gimbal khi APC-R online đưa tốc độ về 0, camera vẫn xác nhận WB. |
| [x] F03 · gamepad | Gán CAM, tâm trục, deadband, chiều và nút theo controller. Input trong deadband giữ trục dừng. Rút khi đang pan thì dừng; nối lại giữ mapping, từ chối input thuộc phiên cũ. |
| [x] F04 · Remote | Hai fixture Direct/Glue phát mẫu joystick, encoder iris và nút Stop/Recall qua router. Test đổi mapping và kiểm giá trị feedback theo CAM. UI thể hiện phản hồi nút hoặc OLED mô phỏng theo fixture. |
| [x] F05 · ATEM | Chuyển PVW và PGM sang CAM 2 trong lúc UI vẫn chọn CAM 1. Khi ngắt ATEM, Overview ghi tally cũ và vô hiệu phiên qua switcher, đường IP vẫn trả kết quả. Phần tally trên Live View cần luồng F09 ở đợt 2. |
| [ ] F06 · firmware | Đã đối chiếu quy trình bàn giao với hướng dẫn hãng. Ca cập nhật, đọc lại phiên bản và điều khiển sau reboot cần APC-R thật. |
| [x] F07 · Companion | Client TCP thử nghiệm gửi nhiều dòng JSON trên một kết nối, nhận phản hồi theo lệnh, gọi preset và REC đúng session. Client mới đọc được snapshot sau reconnect. Module Companion thương mại và giao thức thiết bị cần đối chiếu riêng. |
| [x] F08 · preset | Lưu theo CAM/slot; recall riêng shading hoặc vị trí, kiểm trường ngoài lựa chọn. Stop trước khi phản hồi về giữ giá trị cũ. Test cả nút controller, UI, TCP, slot trống, gimbal rời và đọc cấu hình bằng tiến trình desktop mới. |

Chạy `cargo test --manifest-path src-tauri/Cargo.toml --locked` và `npm run test:desktop` trong `desktop/`. Bộ test gồm 7 ca Rust và 2 kịch bản WebView2; dùng EXE và WebView2Loader.dll trích từ bộ cài NSIS x64 SHA-256 `3396daf1c248e1a735a6628a460848802b70271612d7e590bda08483e72001ab`. Bảng phụ thuộc bên dưới ghi phần nghiệm thu vật lý của từng mã.

### Đợt 2 và phần Multi-Operator đợt 3 trên bàn thử mô phỏng

Đã chạy 9/9 test Rust và 4/4 kịch bản WebView2 trên Windows x64. Test desktop dùng EXE và WebView2Loader.dll trích từ bộ cài NSIS debug có SHA-256 `f31f2e9ef057367c06c05bd5d7c1ac188e14c10ccf81cd13c814316a6c6dbabb`. Linker GNU vẫn cảnh báo trùng manifest. Chưa kiểm cài đặt trên máy sạch.

- [x] **F09 và tally F05 trên nguồn hình mô phỏng.** Live View chuyển từ 360p sang 180p, giữ profile theo serial sau reload. Bật viền nét, zebra, LUT đơn sắc và histogram, kiểm pixel viền nét và so snapshot Rust trước/sau. Ngắt video CAM 1, đổi iris từ 4 sang 7, nối lại và kiểm tally cũ khi ngắt ATEM. Kiểm lại sau khi sửa lỗi nguồn hình không trả frame sau reload. Mở cùng CAM trên Monitor, ngắt/nối hình từ hai cửa sổ, đóng Monitor và kiểm frame tại cửa sổ chính.
- [x] **P01 trên lưới mô phỏng.** CAM 1 active, CAM 3 mất hình, gọi slot 2 trên CAM 4. Cả hai bố cục ghi nhận đúng cặp gửi/xác nhận của CAM 4, mã 11 và 15. Các ô còn hình đạt 25 FPS và bộ đếm rơi bằng 0 tại thời điểm lấy mẫu. Đã đổi nguồn ô đầu sang CAM 9, đặt nhãn và làm mới. Xem [log theo thứ tự CAM](./docs/grid-2026-12-12.jsonl), [lưới 4](./docs/grid-4.webm) và [lưới 9](./docs/grid-9.webm). Mỗi clip ghép 12 ảnh chụp ở nhịp phát 6 FPS, chỉ dùng đối chiếu giao diện.
- [x] **UI-02 trên mô phỏng.** Kiểm lưới 9 ô với CAM 1 PGM mất hình và CAM 2 active PVW. Cả hai vẫn có nhãn REC. Recall CAM 2 đưa iris từ 11 về 4 và log xác nhận đúng đích.
- [x] **P05 trên controller mô phỏng.** Kiểm Master và Fixed ID, pan CAM 1 đồng thời zoom CAM 2, rút/nối controller A, giữ tốc độ B, từ chối tranh quyền, tiếp quản và nhả. Test Rust kiểm input cũ bị từ chối. Mở tiến trình mới đọc lại mapping và kiểm zoom đã dừng. Mỗi CAM có một trục APC-R được chọn và một trục zoom độc lập.

### Kiểm thử desktop đợt 3–5 và HTTP · 12/12/2026

Bản debug Windows x64 đã qua 13 test Rust và 14 kịch bản WebView2. Chạy ứng dụng trích từ bộ cài NSIS cùng WebView2Loader.dll trên máy phát triển. [Nhật ký chạy và SHA-256](./docs/desktop-pro-2026-12-12.txt) · [test giao diện](./desktop/tests/pro.test.mjs) · [test Companion](./desktop/tests/lab.test.mjs). Các dấu tích dưới đây chỉ áp dụng cho phạm vi ghi trên từng dòng.

- [x] **F09 · HTTP cục bộ.** Chạy riêng JPEG polling và MJPEG với ảnh 320 × 180. Kiểm pixel đỏ, số frame và số yêu cầu HTTP. Ngắt máy chủ, kiểm báo mất hình, đổi iris thành 9 rồi phát lại và kiểm pixel. Cần CORS, không dùng tài khoản.
- [x] **P04 và UI-03 · cue mô phỏng.** Dừng Sequence khi đang chuyển slot, kiểm Zoom Loop trên CAM khác vẫn chạy. Kiểm Shake, thiếu APC-R, tháo motor, tranh quyền, tiếp quản, Tab và Enter tại Stop. Companion Start/Stop, khởi động tiến trình khác đọc lại bank và arm, không tự chạy cue.
- [x] **P02 · Link mô phỏng.** Panel gửi 5549 K và iris 7, đọc lại 5500 K và 7. Kiểm WB chiều về, không phát lặp, hủy phản hồi cũ khi ngắt switcher và đổi tally khi Link tắt.
- [x] **P06 và phần sao chép UI-04 · mô phỏng.** Từ chối bản xem trước khi nguồn thay đổi, bỏ qua iris Auto, kiểm làm tròn shutter 1/125 → 1/130. Ngắt CAM 4 trước khi áp dụng, nối lại và thử riêng iris, giữ shutter 1/50.
- [x] **P08 và phần recorder UI-04 · mô phỏng.** Thử nhóm từ UI và Master, recorder riêng, media đầy, mất phản hồi sau Start và đọc lại. Reload trong khi ghi, đổi arm rồi Stop đúng nhóm ban đầu.
- [x] **P03/P09 · định tuyến mẫu input trong ứng dụng.** VISCA đổi WB/Tint, đổi CAM khi đang pan và nhả đích cũ. Canon XC nhận zoom, focus và iris. Ngắt VISCA giữ zoom của Canon. Kiểm Stop và phân biệt panel online khi CAM offline.
- [x] **P07 · cửa sổ xuất Windows tại trạm.** Theo CAM 1 → 2, khóa CAM 3, đổi active, ngắt và nối hình rồi đóng bằng Esc.
- [x] **UI-05 · một phần trên WebView2.** Cửa sổ 480 × 560 ở DPR giả lập 1 / 1,5 / 2. Kiểm cạnh phải của nút, ô nhập, danh sách và canvas cùng focus tại Stop VISCA.

### Kiểm bổ sung trên Windows · 12/12/2026

- [x] **Mục 8.4 · dựng lại bản thử.** Checkout sạch `3fb77dd`, dùng lại thư mục đích Cargo, cài npm theo lockfile và đóng gói NSIS debug x64. Đạt 13 test Rust, 16 ca WebView2 và 2 ca diễn tập/phục hồi trên EXE trích từ bộ cài. GNU ld vẫn cảnh báo trùng manifest. [Lệnh, môi trường, SHA-256 và kết quả](./docs/desktop-rehearsal-2026-12-12.txt).
- [x] **F09/P01 và UI-05 · JPEG cục bộ.** Kiểm pixel riêng của 4 rồi 9 URL. Trả HTTP 503 cho CAM 1, xác nhận tám bộ đếm còn lại tăng và đúng hình sau khi nối lại. Kiểm pixel khi bật/tắt Zebra, viền nét, LUT và Scope. Kiểm vị trí nhãn CAM, PGM/PVW và REC với ảnh gần trắng và gần đen tại DPR giả lập 1 / 1,5 / 2.
- [x] **UI-06 · bàn phím và phản hồi tại trạm.** Mở Chi tiết bằng Enter, đóng bằng Esc hoặc Enter tại nút Đóng, kiểm focus trở về nút mở. VISCA và Canon XC mô phỏng giữ đúng đích cuối khi ngắt. Cửa sổ xuất báo về CAM 3, tên màn hình Windows, mất hình và phục hồi. Sau khi đóng, trạm bỏ phản hồi cũ.
- [x] **Mục 7 · [diễn tập mô phỏng](./desktop/tests/rehearsal.mjs).** Sao chép 5500 K và iris 7. Hai controller giữ CAM 1/2, cue CAM 3, hai panel CAM 4. Khóa xuất CAM 1, ghi nhóm rồi chuyển Program sang CAM 2. Ngắt hình CAM 1 vẫn giữ REC và kết nối. Từ thao tác nối lại đến khi test thấy frame trên cửa sổ xuất mất 101 ms trong lượt này. Cuối ca các trục, cue và ghi đều dừng.
- [x] **Mục 8.6 · [phục hồi cấu hình mô phỏng](./desktop/tests/rollback.mjs).** Sao lưu simulation-v1.json từ bản trước, recall slot 1 trên bản mới được iris 7, lưu lại thành 9, phục hồi file khớp từng byte rồi chạy bản trước và recall được 7. [Hướng dẫn chạy lại](./README.md#diễn-tập-và-phục-hồi-cấu-hình-mô-phỏng).

### Hồi quy đợt 6 và nguồn video cục bộ · 12/12/2026

NSIS debug x64 trên máy phát triển. Đạt 13 test Rust, 19 ca desktop, 5 ca nguồn video ngoài, 2 lượt diễn tập và 1 ca phục hồi cấu hình. [Lệnh, SHA-256 và trích log](./docs/desktop-qa-2026-12-12.txt).

- [x] **Mục 7 · tắt Pro trên cùng EXE, F01–F05 và F07–F09 mô phỏng.** Kiểm ghép camera, tally, APC-R, gamepad, hai Remote, TCP, preset, Live View và OSD. Kiểm Rust chặn lệnh Pro từ UI và Companion. Mapping Master dùng CAM đã gán, controller thứ hai không giành trục. Sau khi lưu preset và bật lại Pro, mapping và cue vẫn khớp. [Test điều khiển](./desktop/tests/lab.test.mjs) · [test hình](./desktop/tests/views.test.mjs).
- [x] **F09 · nhận qua [cầu nối FFmpeg](./desktop/media-bridge.mjs) trên loopback khi tắt Pro.** [Test](./desktop/tests/transports.mjs) phát H.264 qua RTSP/TCP, SRT listener, RTP/MPEG-TS và UDP/MPEG-TS, chuyển thành MJPEG nội bộ. Cả bốn ca kiểm pixel đỏ, ngắt máy phát, chờ báo mất hình, đổi iris mô phỏng lên 9 rồi phát lại và kiểm pixel xanh. FFmpeg và MediaMTX chạy ngoài bộ cài.
- [x] **Mục 7 · đo tải mô phỏng 4/9 ô.** Hai controller giữ pan và zoom, cue và panel hoạt động, ghi nhóm và xuất CAM 1 trên Windows. Sau 2 giây làm nóng, lấy 8 mẫu GPU. CPU 2,06/4,39%, GPU trung bình 3,97/7,32%. Từng ô và cửa sổ xuất tăng 257/249 số thứ tự frame trong khoảng theo dõi. Tại lần đọc cuối, lưới 4 đạt 25 FPS, lưới 9 đạt 24–25 FPS, bộ đếm rơi đều 0. Nối hình đến khi test thấy frame xuất mất 124/115 ms. [Số liệu và trạng thái từng bước](./docs/load-4-9-2026-12-12.jsonl). Chờ ngưỡng PO, đo VRAM, p95 lệnh và trễ tại đầu nhận thật.
- [x] **Mục 8.6 · kiểm lại cấu hình với bản trước 7e1924a.** Mở slot iris 7, lưu 9 ở bản mới, phục hồi khớp từng byte, bản trước recall lại được 7. Phạm vi là simulation-v1.json.

### Nhận video trực tiếp trong ứng dụng Windows · 12/12/2026

- [x] **F09 · tích hợp RTSP/TCP, SRT listener, RTP và UDP vào Live View.** Tắt Pro, nhập URL trực tiếp trong ứng dụng, dùng FFmpeg ngoài bộ cài. Với từng nguồn H.264 320 × 180, 25 FPS trên loopback, kiểm pixel đỏ, ngắt nguồn, báo mất hình, đổi iris mô phỏng lên 9, phát lại và kiểm pixel xanh. Đã chạy lại cả bốn ca qua cầu nối HTTP cũ cùng các ca MJPEG và JPEG polling.
- [x] **P01 · 4/9 nguồn UDP cục bộ.** Chạy các máy phát MPEG-TS 320 × 180, 10 FPS với mức xám khác nhau. Đối chiếu pixel theo CAM ở cả hai lưới. Trong lưới 9, dừng CAM 1, kiểm tám ô còn lại tiếp tục tăng số frame, phát lại CAM 1 với mức xám mới và đối chiếu lại cả chín ô.
- [x] **Mục 8.5 · hai ca lỗi trên máy phát triển.** Trỏ tới FFmpeg không tồn tại, kiểm thông báo hướng dẫn và trở về SIM có frame. Đóng cưỡng bức ứng dụng khi FFmpeg chờ UDP, kiểm cổng đang bận được giải phóng.

[Kiểm thử video](./desktop/tests/transports.mjs) · [Lệnh, kết quả và SHA-256](./docs/direct-video-2026-12-12.txt) · [Cách nhập URL](./README.md#nhận-video-qua-ffmpeg-ngoài-bộ-cài)

### Đầu ra RTSP và đo tải trên Windows · 12/12/2026

- [x] **P07 · xuất RTSP/TCP trên cùng máy.** Từ EXE trích trong NSIS, [test đầu nhận](./desktop/tests/rtsp-output.mjs) giải mã H.264 640 × 360 bằng FFmpeg qua MediaMTX. Kiểm CAM 1 đỏ, theo Live View sang CAM 2 xanh, khóa lại CAM 1 khi CAM 2 vẫn active. Ngắt hình cho khung đen, nối lại cho khung đỏ. Đóng client và dừng relay vẫn thấy Live View tăng số frame. Kiểm phát lại sau khi dừng bằng nút và sau khi mở lại relay. Lõi từ chối phát khi tắt Pro. [Cách chạy](./README.md#phát-rtsp-cục-bộ-từ-video-output-pro).
- [x] **Mục 7 · đo bộ nhớ GPU và p95 WB trên mô phỏng.** Lưới 4/9 với một cửa sổ xuất Windows, mỗi lượt 40 xác nhận CAM 2, không timeout. P95 gồm 50 ms trễ mô phỏng lần lượt là 66,556 và 65,335 ms. Bộ nhớ GPU riêng cao nhất theo tiến trình là 134,82 và 153,14 MiB, bộ nhớ dùng chung cao nhất 34,21 MiB cả hai lượt. [Mẫu thô](./docs/load-wb-2026-12-12.jsonl) · [Bản dựng và cách đo](./docs/rtsp-output-2026-12-12.txt). Chờ PO duyệt ngưỡng và đo trên thiết bị thật.
- [x] **Mục 8.6 · phục hồi cấu hình mô phỏng với bản trước f2c1d5e.** Đã đọc slot iris 7 ở bản mới, lưu 9, phục hồi đúng từng byte và đọc lại 7 bằng EXE cũ. Chưa thử hạ phiên bản bằng bộ cài.

### Hình chuyển động, truy cập bằng bàn phím và gói QA · 12/12/2026

Windows x64 debug, 14/14 test Rust, 20/20 ca desktop và 4/4 ca RTSP và phục hồi. [Kết quả, SHA-256 và mẫu đo trước/sau sửa](./docs/rtsp-motion-2026-12-12.txt).

- [x] **UI-05 · tên truy cập và bàn phím trên WebView2.** [Test](./desktop/tests/views.test.mjs) không tìm được nhóm camera trên bản 98ae896. Đã đặt tên nhóm, từng ô và hình, tắt thông báo tự động cho bộ đếm frame và ghi CAM trong cảnh báo mất hình. Kiểm cả 9 ô, chọn CAM 9, ngắt và nối hình bằng Enter, kiểm focus và cảnh báo ở 480 × 560 với DPR giả lập 1 / 1,5 / 2. Chưa nghe bằng trình đọc màn hình.
- [x] **P07 và mục 7 · đo RTSP/TCP với hình chuyển động trên loopback.** [Đầu nhận FFmpeg](./desktop/tests/rtsp-motion.mjs) giữ kết nối khi theo CAM 1, theo CAM 2 rồi khóa CAM 1. Kiểm mã khung, thanh di chuyển, mức xám và hai biên đen khi đưa nguồn 4:3 lên 640 × 360. Trước sửa có 0 / 13 / 9 khung lặp trên 30 mẫu mỗi bước. Sau khi cho phép chờ khung mới tối đa 20 ms, lượt đo lại không thấy lặp hoặc bỏ số trong 90 mẫu. P95 từ lúc gửi MJPEG đến lúc nhận đủ pixel giải mã là 163 / 165 / 147 ms. Chờ PO duyệt ngưỡng và kiểm LAN.
- [x] **Mục 8.6 · gói thử cục bộ và phục hồi bằng EXE.** Đã giải nén Middle-Control-QA-20261212.zip và kiểm 7 tệp theo SHA-256, gồm NSIS mới, hai cặp EXE/DLL, cấu hình relay và [hướng dẫn](./docs/windows-qa-2026-12-12.md). Dùng EXE 98ae896 lưu iris 7, bản mới đọc 7 rồi lưu 9, phục hồi file khớp từng byte và bản cũ recall được 7. Chưa chạy hạ phiên bản bằng NSIS.

### Record Center và phục hồi sau mất kết nối · 12/12/2026

Kiểm trên Windows x64 với recorder mô phỏng. [Kết quả và SHA-256](./docs/record-center-2026-12-12.txt) · [test lõi](./desktop/src-tauri/src/studio/recorder.rs) · [test WebView2](./desktop/tests/pro.test.mjs).

- [x] **P08 và UI-04 · trạng thái ghi và dung lượng mô phỏng.** Khi mất phản hồi Start, Overview và Live View báo “REC chưa xác nhận”. Live View thay nút Bật REC bằng Đọc lại REC. Mỗi thiết bị có 60 phút khi trống. Kiểm đồng hồ giảm, hết dung lượng đúng lúc, báo lỗi tại hàng, thay media và ghi lại riêng HyperDeck A trong khi ATEM Master tiếp tục ghi.
- [x] **Mục 7 · mất switcher khi ghi mô phỏng.** Ngắt ATEM, Stop nhóm qua UI và kiểm deck còn kết nối đã dừng. Cho camera dừng độc lập lúc mất mạng. Khi nối lại, lõi đọc được camera đã dừng và Master vẫn ghi, không tự phát lại lệnh. Stop tiếp theo kết thúc nhóm.
- [x] **UI-05 · bàn phím trong Record Center.** WebView2 ở 480 × 560, DPR giả lập 1 / 1,5 / 2. Nhận diện 13 nhóm thiết bị, kiểm phạm vi Stop, cạnh phải của nhãn và điều khiển, dùng Space để arm, Enter để đọc lại HyperDeck B và dừng nhóm. Còn kiểm bằng trình đọc màn hình và DPI vật lý.
- [x] **Mục 7 và 8.6 · diễn tập và phục hồi cấu hình bằng EXE.** Hai lượt 4/9 ô vẫn ghi khi mất riêng hình CAM 1. Hình xuất trở lại sau 117/126 ms. Kiểm đủ 7 tệp trong ZIP QA, dùng EXE cũ của bản 121145d lưu iris 7, bản mới lưu 9, khôi phục cấu hình khớp từng byte và recall lại 7 bằng EXE cũ.

### Điều hướng và bảng điều khiển trên WebView2 · 12/12/2026

Kiểm trên EXE trích từ NSIS debug x64, dùng camera và controller mô phỏng. [Kịch bản kiểm thử](./desktop/tests/pro.test.mjs) · [Kết quả và SHA-256](./docs/navigation-2026-12-12.txt).

- [x] **P02 · mất ATEM.** Khi ngắt switcher, Link ngừng đồng bộ và không cho gửi từ panel. Đổi iris của CAM 1 từ 4 lên 8 qua IP, nối lại và bật Link thì panel đọc được 8. CAM 9 thiếu profile có lý do và không có nút bật Link.
- [x] **P01 và UI-02 · tên nút preset theo ô.** [Test Multi View](./desktop/tests/views.test.mjs) gọi preset 2 trên CAM 4 ở cả lưới 4 và 9, rồi gọi preset 1 trên CAM 2 khi CAM 1 mất hình. Tên truy cập và CAM trong nhật ký khớp nhau.
- [x] **P05 và UI-03 · bảng Multi-Operator.** Hiển thị ba controller, operator, chế độ và đích lệnh mới bên cạnh trục thực sự đang giữ. Chuyển active sang CAM 2 khi Gamepad ở Master vẫn giữ pan CAM 1 ở 50%. Nhả cần xóa trạng thái giữ. Controller Fixed ID vẫn trỏ CAM 1.
- [x] **P06 và UI-04 · bảng Replicate Settings.** Đổi đích, trường hoặc quyền làm tròn khiến nút áp dụng biến mất khi lựa chọn khác bản xem trước. Kiểm shutter nguồn 125, CAM 3 từ 50 lên 130, CAM 9 bỏ qua do thiếu profile. Đối chiếu tổng kết một trường xác nhận, một bỏ qua và giá trị trên cả chín CAM.
- [x] **UI-05 và UI-06 · điều hướng và trợ năng tự động.** Ở 480 × 560 với DPR giả lập 1 / 1,5 / 2, Enter và Tab đến đúng vùng qua 12 liên kết. Hai bảng không tràn. Kiểm tên nút trong cây trợ năng WebView2, nút Đóng và focus khi thoát hộp thoại VISCA, Canon XC và Video Output.

- [x] **Mục 7 và 8.6 · hồi quy trên bản giao diện mới.** Đạt 16/16 test Rust, 27/27 ca desktop, hai lượt diễn tập 4/9 ô và một ca phục hồi cấu hình bằng EXE. Sau khi nối lại hình CAM 1, cửa sổ xuất có frame sau 112/103 ms trong hai lượt này.

### Multi View, ATEM Link và tranh quyền trên Windows · 12/12/2026

Đạt 16/16 test Rust, 31/31 ca desktop và 4/4 ca bổ sung trên Windows x64. [Lệnh, kết quả và SHA-256](./docs/ui-routing-2026-12-12.txt). Camera, controller, panel và recorder trong các ca dưới đây đều là mô phỏng.

- [x] **WF-P01 và UI-02 · nhãn và mất hình.** Đặt tên CAM 9, đổi lưới 9 → 4 → 9, chuyển giữa tên và serial. Khi ngắt hình, ô giữ thời điểm frame cuối, hiện 0 FPS và không báo frame đang phát. Kiểm ở 480 × 560 với DPR giả lập 1 / 1,5 / 2 và kiểm FPS sau khi nối lại.
- [x] **WF-P02 · yêu cầu và giá trị xác nhận.** Panel yêu cầu 5549 K, camera xác nhận 5500 K. Đổi riêng iris trên CAM 1 vẫn giữ nguồn WB là panel. Kiểm PGM và PVW cùng lúc, cảnh báo mất ATEM hoặc mất CAM và đọc lại sau khi bật Link.
- [x] **P04/P05 và UI-03 · Stop và tiếp quản.** Dùng Tab và Enter dừng Zoom Loop CAM 1 khi chọn CAM 2. Pan CAM 1 và Sequence CAM 2 vẫn chạy. Với cả VISCA và Canon XC, kiểm đúng tên panel, chuyển tilt sang pan của controller và giữ zoom của panel. Stop panel chỉ dừng zoom trong tình huống này.
- [x] **UI-05 · Windows UI Automation.** [Test ở cấp Windows](./desktop/tests/windows-uia.test.mjs) đọc được tên của 128 nút, đối chiếu tên preset trên cả 9 CAM, nút điều khiển panel và các nút Stop. Còn kiểm giọng đọc thực tế.
- [x] **Mục 7 và 8.6 · diễn tập và phục hồi cấu hình.** Cả hai lưới 4/9 ô đều mất dấu hiệu frame đang phát khi ngắt CAM 1 và nhận frame mới sau 101 ms khi nối lại. Kiểm sao lưu, đổi iris 7 → 9 và khôi phục cấu hình để EXE trước gọi lại iris 7. Phạm vi phục hồi là `simulation-v1.json`.

### Thao tác bằng bàn phím trên Windows · 12/12/2026

Kiểm trên EXE trích từ bộ cài Windows x64 với thiết bị mô phỏng. [Lệnh, kết quả và SHA-256](./docs/ui-workflows-2026-12-12.txt).

- [x] **WF-P04 và UI-03 · thứ tự preset.** Dùng Enter chuyển chuỗi 1,2,1 thành 2,1,1 và chuyển ngược lại. Kiểm giới hạn đầu/cuối, lưu thứ tự mới, chạy và đối chiếu bước 1/3 với slot 2, bước 2/3 với slot 1 rồi Stop CAM 1.
- [x] **WF-P06 và UI-04 · chỉnh bản xem trước.** Kiểm trạng thái Chọn → Xem trước → Kết quả. Chỉnh lựa chọn trả focus về ô máy nhận, giữ CAM 2 đã chọn và ẩn nút Áp dụng cho đến khi có bản xem trước mới.
- [x] **WF-P08 và UI-04 · đi tới hàng lỗi.** Giả lập hai HyperDeck đầy cùng lúc. Dùng Enter tới hàng B rồi A, kiểm focus, lý do lỗi và việc bỏ từng nút sau khi thay media. Không phát lệnh ghi nhóm.
- [x] **UI-05 · các nút mới.** Kiểm tên truy cập và vùng hiển thị khi focus ở 480 × 560 với DPR giả lập 1 / 1,5 / 2. Windows UI Automation đọc được tên 137 nút trong trạng thái thử, bao gồm các nút mới.

### UI-05 · focus và thông báo trên Windows · 12/12/2026

Trên nền 08bce03, đã tái hiện ba lỗi mất focus và thông báo lỗi thiếu tên recorder. Sau sửa, 16/16 test Rust và 38/38 test desktop đạt trên máy phát triển. Chạy lại [bốn ca UI-05](./desktop/tests/pro.test.mjs) trên EXE trích từ NSIS debug x64 đều đạt. [Windows UI Automation](./desktop/tests/windows-uia.test.mjs) đọc được tên 137 nút. SHA-256 bộ cài `2C1AAA25E800FB4AE1820B07AFD5E295E054837AC73B5CCFBF459342C15AF453`. GNU ld vẫn cảnh báo trùng manifest.

- [x] **Automations · mô phỏng.** Nhấn Enter chạy cue CAM 1, kiểm focus hiển thị trên Stop cue CAM 1, nhấn Enter lần nữa và xác nhận lõi đã dừng cue.
- [x] **Record Center · mô phỏng.** Kiểm Start → Stop → Start giữ đúng nguồn UI hoặc Master, nhóm trống sau Stop. Nút có focus nằm trong cửa sổ 480 × 560 ở DPR giả lập 1 / 1,5 / 2.
- [x] **VISCA và Canon XC · mô phỏng.** Khi ngắt bằng phím, focus về nút Gán của đúng panel. Thông báo ghi tên panel và CAM vừa ngắt.
- [x] **Record Center · cây trợ năng WebView2.** Khi hai deck đầy, từng thông báo chứa đúng tên HyperDeck A hoặc B và lý do Media đầy. Đã kiểm thuộc tính aria-atomic của từng hàng.

### UI-05 · mô tả tại vị trí focus · 12/12/2026

Ba ca kiểm mô tả tại focus trả về chuỗi trống trên bản NSIS có SHA-256 bắt đầu bằng `2C1AAA25`. Sau sửa, 16/16 test Rust và 38/38 test desktop đạt. Chạy lại 7/7 ca UI-05 trong [Pro](./desktop/tests/pro.test.mjs) và [Windows UI Automation](./desktop/tests/windows-uia.test.mjs) đạt trên EXE trích từ NSIS debug x64 mới, SHA-256 bộ cài `A8B3EA3D192A46FAE832A381FB685DF052437AE61A33CE860326E90CC2D10E62`. GNU ld vẫn cảnh báo trùng manifest.

- [x] **Stop nhóm trên WebView2.** Kiểm mô tả của nút Stop từ UI và Master theo danh sách thành viên thực tế của nhóm mô phỏng. Kiểm thêm nhóm ATEM Master và HyperDeck B sau khi đọc lại REC tại 480 × 560, DPR giả lập 1 / 1,5 / 2.
- [x] **VISCA và Canon XC mô phỏng.** Gán panel vào CAM 1 rồi chọn CAM 2. Khi ngắt, nút Gán vào CAM 2 hiện trọn trong cửa sổ và có mô tả đúng panel vừa ngắt khỏi CAM 1. Gán lại bằng Enter thì mô tả ngắt cũ biến mất.
- [x] **Hai HyperDeck mô phỏng cùng đầy.** Nhấn Enter tới hàng B rồi A, kiểm mô tả tại focus chứa đúng tên deck và lỗi Media đầy. Windows UI Automation đọc được tên 138 nút, hai thông báo ngắt panel và hai lỗi Media đầy.

### UI-04 đến UI-06 · thử lại từng trường và mất kết nối camera · 12/12/2026

Đã tái hiện hai lỗi và bổ sung [hai ca kiểm thử WebView2](./desktop/tests/pro.test.mjs). Đạt 16/16 test Rust. Trên EXE và WebView2Loader.dll trích từ NSIS debug x64, đạt 40/40 test desktop và 1/1 test Windows UI Automation (138 nút). SHA-256 bộ cài `4A43374F77E5BF45D364CDBDD1E1798585641C08A10CDB4D7237E4765E61187B`. GNU ld vẫn cảnh báo trùng manifest.

- [x] **UI-04, UI-05 · Replicate Settings mô phỏng.** Ngắt CAM 4 sau khi xem trước WB và iris. Sau Áp dụng, focus tới nút thử lại đầu tiên. Tab tới iris, kiểm mô tả lỗi chuyển từ “Phiên đã đổi” sang “Mất kết nối” khi thử lại. Nối lại và nhấn Enter, focus tới giá trị iris đã đọc lại, WB vẫn chờ thử lại. Kiểm ở 480 × 560 với DPR giả lập 1 / 1,5 / 2.
- [x] **UI-06 · VISCA và Canon XC mô phỏng.** Khi cả hai panel đang điều khiển CAM 1, ngắt CAM 1 rồi chọn CAM 2. Kiểm tên panel và đích lỗi trong từng thông báo, nhãn dữ liệu cũ, nút pan và Enquiry bị khóa, nút ngắt panel vẫn dùng được. Nối lại CAM 1, gửi Enquiry từ cả hai panel và kiểm tốc độ pan, zoom đều bằng 0.

### UI-05, UI-06 và WF-P07 · lỗi xuất RTSP trên Windows · 12/12/2026

Trên nền `19da3e3`, ca thiếu FFmpeg thất bại vì thông báo thiếu CAM và URI. Sau sửa, đạt 16/16 test Rust, 41/41 test desktop, 1/1 Windows UI Automation (138 nút) và 3/3 ca RTSP cục bộ. SHA-256 EXE trích từ NSIS cho bộ hồi quy là `A2C581D38FA77BE0F15BE146C2A36287FA6C23C1713DF646B8AFD35FFCD1FDDA`. Lần đóng gói đầu báo tệp đang dùng ở bước cuối. Đã đóng gói lại thành công và chạy lại ca thiếu FFmpeg, Windows UI Automation và cả ba ca RTSP trên EXE trích từ bộ cài debug x64 có SHA-256 `F241B9449D2A6E228F9ED707CC3868462DEEC88174420A0D76D7BC4EC8EB4EE3`. GNU ld vẫn cảnh báo trùng manifest.

- [x] **Lỗi khởi động và thử lại bằng bàn phím.** [Test WebView2](./desktop/tests/pro.test.mjs) kiểm CAM 1, 2, 3 ở 480 × 560 với DPR giả lập lần lượt 1 / 1,5 / 2. Khi thiếu FFmpeg, nút Phát RTSP giữ focus và có mô tả lỗi kèm CAM, URI. Đổi sang CAM 4 rồi mở Chi tiết vẫn thấy đúng tuyến đã lỗi. Escape trả focus về nút mở.
- [x] **Mất kết nối và phục hồi trên loopback.** [Test đầu ra](./desktop/tests/rtsp-output.mjs) ngắt MediaMTX khi phát CAM 1, đối chiếu lỗi ở bảng và cửa sổ chi tiết, kiểm Live View vẫn chạy. Sau khi khởi động lại MediaMTX, dùng Enter phát lại, kiểm lỗi cũ biến mất và FFmpeg nhận đúng hình. Dùng Shift+Tab và Enter dừng phát, kiểm trạng thái Đã dừng. [Test hình chuyển động](./desktop/tests/rtsp-motion.mjs) đối chiếu bộ đếm và tỉ lệ hình khi theo CAM 1 → CAM 2 rồi khóa CAM 1. AT-P07 qua LAN và các đầu ra vật lý vẫn chờ lab.

### WF-P04 và WF-P08 · kiểm tra trước khi Start trên Windows · 12/12/2026

Trên bản `0ef905e`, WebView2 trả về mô tả trống khi Tab tới Start cue lúc mất APC-R và khi chọn Start nhóm sau khi Arm HyperDeck B. Đã bổ sung [hai ca kiểm thử giao diện với thiết bị mô phỏng](./desktop/tests/pro.test.mjs).

- [x] **WF-P04 · Automations.** Ngắt LAN APC-R hoặc tháo gimbal khi Camera Shake đang chạy. Kiểm cue dừng, Start nêu đúng CAM và thiết bị thiếu khi nhận focus, Enter không chạy được. Nối lại phải bấm Start mới chạy. Tháo motor không ngắt Shake chỉ dùng pan, nhưng chặn Shake có trục zoom và Zoom Loop.
- [x] **WF-P08 · Record Center.** Kiểm hai nút Start từ UI và Master đọc được số lượng và tên đích. Đổi Arm từ HyperDeck B sang ATEM Aux trong khi ghi. Stop vẫn áp dụng cho ATEM Master và HyperDeck B. Sau Stop, focus về Start cùng nguồn. Đối chiếu danh sách xem trước với thành viên thực tế của lần Start kế tiếp trong mô phỏng.

Đạt 16/16 test Rust và 43/43 test desktop trên EXE trích từ NSIS lần đầu. Lần đầu báo tệp đang dùng ở bước cuối. Đã đóng gói lại thành công bằng `npm run tauri build -- --debug --bundles nsis`. Trên EXE trích từ bộ cài mới, đạt 4/4 ca gồm UI-03 tranh quyền và Stop, hai ca trên và Windows UI Automation (138 nút). SHA-256 bộ cài debug x64 `46EFF85A1AA178A93507CD9B40E6EC76803EAF19DAFE7D22AE0E86726BB8695C`. GNU ld vẫn cảnh báo trùng manifest.

### WF-P06 và UI-05 · phạm vi sao chép và Stop trên Windows · 12/12/2026

Trên bản `4c83d3d`, hai ca kiểm thử thất bại khi nguồn đổi iris sau bước xem trước và khi chỉ chọn CAM 9 thiếu profile. Sau sửa, đạt 16/16 test Rust. Trên EXE trích từ NSIS debug x64 (nén zlib), đạt 44/44 test desktop và 1/1 Windows UI Automation (138 nút). SHA-256 bộ cài `B7A18CAED09E29262B125371DC24E0D4EA19E41E4B7FCD3F99B78187DFB48F8B`. GNU ld vẫn cảnh báo trùng manifest.

- [x] **WF-P06, UI-04 · phạm vi Áp dụng trong mô phỏng.** [Kiểm thử WebView2](./desktop/tests/pro.test.mjs) xác nhận Enter không gửi lệnh khi mọi trường đều bị bỏ qua. Chọn CAM 9 và CAM 3 với WB và iris. Bảng ghi 2 máy đã chọn, nút Áp dụng ghi 1 máy. Mô tả khi focus nêu CAM 3, 2 trường áp dụng và 2 trường bỏ qua. Đối chiếu kết quả đọc lại từng trường.
- [x] **WF-P06, UI-05 · nguồn thay đổi.** Kiểm khóa Áp dụng khi đổi iris hoặc bật Iris Auto, khóa Thử lại khi đổi shutter nguồn, kiểm mô tả lý do tại nút và giá trị đích sau Enter. Gửi trực tiếp yêu cầu theo bản xem trước cũ để kiểm lõi từ chối.
- [x] **UI-05 · Stop với hình gần trắng và gần đen trên WebView2.** [Kiểm thử Multi View](./desktop/tests/views.test.mjs) dùng 9 nguồn JPEG qua HTTP cục bộ ở 480 × 560, DPR giả lập 1 / 1,5 / 2. Lần lượt cho CAM 1 và CAM 2 pan 50%, Tab từ Recall tới Stop, kiểm viền focus, vị trí và vùng bấm. Sau Enter, tốc độ về 0, trục được nhả, REC vẫn bật và cả 9 ô còn đúng hình. Scale Windows và màn hình khác DPI vẫn chờ kiểm thực tế.

### WF-P04 và WF-P08 · bước preset và hai chiều đồng bộ REC · 12/12/2026

Kết quả cuối đạt 17/17 test Rust, 47/47 test desktop và 1/1 [Windows UI Automation](./desktop/tests/windows-uia.test.mjs) với 138 nút và tên hai công tắc REC. Test mở lại ứng dụng chờ xác nhận Arm trước Start. Test Video Output gửi Esc ở sự kiện nhấn phím và kiểm cửa sổ đã đóng cùng trạng thái mất phản hồi trên trạm.

Trên bản `5d840c7`, WebView2 thiếu công tắc đồng bộ REC và không mô tả slot trống tại nút Start cue. Sau sửa, kiểm trên EXE Tauri debug x64 với SHA-256 `CF7CB3DB2639F8A5DD3FC725F90E074E03F065C2A1990BC125FC191CDE51AA99`. Bản này dùng thiết bị mô phỏng. GNU ld vẫn cảnh báo trùng manifest.

- [x] **WF-P04, UI-03 và UI-05 · Preset Sequence.** [Test bàn phím](./desktop/tests/pro.test.mjs) nhập 1,2,1 trên CAM 1. Start nêu mỗi slot trống một lần, Enter không chạy cue. Sau khi lưu cả hai slot, bật Iris Auto làm khóa Start và hiện lý do. Tắt Auto rồi Start, kiểm dấu “Đang chạy” và `aria-current` chuyển từ bước 1 sang 2, đổi bank không đánh dấu nhầm, Stop dừng đúng CAM.
- [x] **WF-P08, UI-04 và UI-05 · phạm vi ghi nhóm.** [Test WebView2](./desktop/tests/pro.test.mjs) kiểm cả bốn tổ hợp công tắc. Tắt UI → ATEM Master, UI chỉ ghi HyperDeck A đã arm. Khi bật ATEM Master → nhóm, Start từ Master gồm cả hai máy. Kiểm mô tả khi focus, khóa Start nếu không có đích, khóa lệnh nhóm từ Master khi tắt chiều này và Stop từ UI theo danh sách đã chốt dù đổi arm hoặc đồng bộ. Khi hết đích, focus trở về thông báo hướng dẫn.
- [x] **P08 · lưu tùy chọn mô phỏng.** [Test Rust](./desktop/src-tauri/src/studio/recorder.rs) kiểm cấu hình cũ thiếu hai trường vẫn bật cả hai chiều và lõi chặn lệnh sai phạm vi. Đóng ứng dụng khi đang ghi rồi mở lại với cùng thư mục cấu hình, kiểm cả hai công tắc vẫn tắt, HyperDeck A còn arm và không tự ghi lại.

### WF-P04 và UI-05 · lỗi lưu cue và thông báo bước chạy · 12/12/2026

Đã tái hiện ba lỗi trong [test WebView2](./desktop/tests/pro.test.mjs). Trên EXE debug x64 mô phỏng có SHA-256 `3167800B1D79CD5CA8894566C31A41B1F31EAC35923ED718A988EE3828188764`, đạt 17/17 test Rust và 1/1 [Windows UI Automation](./desktop/tests/windows-uia.test.mjs) với 138 nút. GNU ld vẫn cảnh báo trùng manifest.

- [x] **WF-P04 · kiểm tra trước khi lưu.** Kiểm slot trống trong danh sách, sai miền, số lẻ, quá 64 bước, thời gian, tốc độ, biên độ và Shake thiếu trục. Khi focus Lưu cue, đọc được CAM, bank và lý do. Enter không thay bank cũ. Sau khi chọn Tilt và sửa biên độ về 100, lưu và đọc lại đúng trục.
- [x] **WF-P04 · chờ phản hồi WB.** Với độ trễ mô phỏng 5 giây, Start cue mô tả CAM và mã thao tác đang chờ. Enter không chạy Zoom Loop khi còn chờ. Sau phản hồi, Enter chạy được và Stop dừng đúng CAM.
- [x] **UI-05 · thông báo bước chạy trên WebView2.** Vùng trạng thái chỉ chứa CAM, loại cue, bank, bước và slot. Đồng hồ đếm ngược nằm ngoài vùng này. Khi chọn CAM 2 vẫn theo dõi được bước 2 của CAM 1. Windows UI Automation đọc được nội dung lỗi slot và bước 1/2. Còn kiểm nghe thực tế.
- [x] **UI-05 · hồi quy Multi View.** Lượt desktop đạt 49/50. [Ca HTTP 4/9](./desktop/tests/views.test.mjs) tạo ảnh khi WebView2 đang chuyển trang nên mất ngữ cảnh. Đã chờ camera đầu tiên hiển thị trước khi tạo ảnh và chạy lại riêng ca này đạt 2/2 lần trên cùng EXE.

### Các ca còn chờ

- [ ] **F09 và nghiệm thu P01/P05.** Còn profile camera thật, đối chiếu OSD với thiết bị, 4/9 feed lab và chuyển động thật.
- [ ] **P03, P07, P09 và UI-06.** Còn endpoint giao thức thật, discovery, ONVIF, RC-IP300/1000, đối chiếu HDMI, SDI UltraStudio và thử RTSP trên OBS/panel qua LAN với hình chuyển động, đo trễ và ngắt đầu nhận thật.
- [ ] **P02, P04, P06, P08 và UI-03 đến UI-04 trên thiết bị.** Còn adapter và readback thật, log chuyển động, profile/hiệu chuẩn, dung lượng và clip ghi. Các ca AT-P vẫn mở.
- [ ] **UI-05 · chờ nghe bằng trình đọc màn hình.** Windows đã nhận tai nghe TWS. Cần nghe lỗi Lưu cue, lý do khóa Start cue (slot trống, Iris Auto và chờ WB), bước đang chạy mà không lặp theo đồng hồ, tên hai công tắc REC, phạm vi Start và Stop nhóm, tên panel và CAM khi mất kết nối, tên từng HyperDeck khi cả hai báo đầy, lý do lỗi và giá trị đọc lại sau khi thử lại từng trường.
- [ ] **UI-05 · chờ màn hình thật.** Kiểm focus và Stop với video sáng/tối ở Windows scale 100%, 150%, 200% và khi di chuyển giữa hai màn hình khác DPI.
- [ ] **Đợt 6 · chờ mẫu 4.2.0.** Xác minh định dạng, xây đường nhập và thử nhập lại, xử lý trùng, lỗi giữa chừng và kiểm cấu hình sau nâng cấp theo mục 8.
- [ ] **Đợt 6 · chờ thiết bị.** Diễn tập thiết bị và clip, hồi quy F01–F09 khi tắt Pro (gồm F06).
- [ ] **Đợt 6 · chờ máy Windows sạch và quyết định phát hành.** Kiểm cài đặt, nâng cấp, phục hồi cấu hình và quay lại bộ cài cũ.

Chạy lại theo [README](./README.md). [Test hình](./desktop/tests/views.test.mjs) in log JSON từng lưới. Để tạo lại clip, đặt `GRID_FFMPEG` trỏ tới FFmpeg hỗ trợ MJPEG và libvpx trước khi chạy. [Test controller](./desktop/tests/lab.test.mjs) kiểm hai tiến trình dùng cùng cấu hình.

## 1. Mốc bàn giao và người phụ trách

### Phụ thuộc đợt 0 và buổi lab đợt 1

| Nhóm | Đầu vào đã xác định | Cần xác nhận tại lab / người phụ trách |
|---|---|---|
| Windows và media | WebView2 trên máy phát triển, nguồn bitmap và fixture VP8 cục bộ. [Mô hình phân phối runtime của Microsoft](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/evergreen-vs-fixed-version) | Media/QA ghi profile codec của feed camera, driver, DPI của hai màn hình, runtime trên máy cài sạch. PO duyệt máy tham chiếu, ngưỡng và phương án phân phối. |
| F01, F05 | Adapter mô phỏng IP và ATEM. [Nguồn SDK ATEM của Blackmagic](https://www.blackmagicdesign.com/developer/products/atem/sdk-and-software) | Tích hợp chuẩn bị camera IP, camera qua input ATEM, switcher, firmware và phiên bản SDK. Kiểm pairing, quyền điều khiển lens, iris/WB đọc lại và đối chiếu PGM/PVW trên monitor ATEM. |
| F02, F06 | Quy trình Middle Updater cho APC-R/APC-R Mini. [Bộ công cụ chính hãng](https://www.middlethings.co/support/docs/downloads/) | Kỹ thuật viên ghi serial, firmware trước/sau, dùng USB, LAN và gimbal thật; kiểm từng trục, tốc độ, nhả/Stop và chuyển động đối chứng. |
| F03, F04 | Ba nguồn input mô phỏng có mapping theo thiết bị. | QA cần gamepad thật, Middle Remote, Remote Pro và Glue tương ứng; kiểm nhận diện HID, hiệu chỉnh, rút/cắm, ánh xạ encoder, phản hồi nút và OLED trên từng model. |
| F07, F08 | TCP loopback dùng hợp đồng JSON thử nghiệm; snapshot, preset và REC mô phỏng. | Tích hợp cần Companion cùng module/version dự kiến triển khai và camera hỗ trợ ghi/preset. Kiểm tương thích giao thức, kết quả recall trên lens/gimbal thật, transport và clip sau Stop. |
| Mẫu dữ liệu và quyền | Bộ cài tham chiếu 4.2.0 và hồ sơ phân tích đã có trong dự án. | QA cần cấu hình, mapping, preset do operator xuất cùng kết quả mong đợi. Trưởng kỹ thuật và PO ghi phạm vi quyền dùng/phân phối của từng SDK, driver, tài sản trước khi đóng gói. |

Lịch dự kiến **16 tuần kể từ kickoff**, giả định có một trưởng kỹ thuật kiêm phát triển lõi, một kỹ sư tích hợp thiết bị, một kỹ sư media/Windows, một kỹ sư React/Tauri và một QA. Đại diện sản phẩm (PO) và kỹ thuật viên trường quay tham gia xác nhận hành vi, chuẩn bị lab và duyệt kết quả. Tuần là cửa sổ thực hiện của cả nhóm. Sau đợt 0, trưởng kỹ thuật ước lượng lại theo số profile, SDK được phép dùng và lịch mượn thiết bị.

| Đợt / tuần | Việc có thể đưa vào sprint | Điều kiện bắt đầu | Đầu ra để chuyển đợt |
|---|---|---|---|
| 0 · T1–2 | Lõi và UI dựng desktop, QA dựng hai camera mô phỏng. Media thử đường đưa frame lên cửa sổ Windows. Tích hợp kiểm thiết bị và SDK. | Có checkout, máy dev Windows và tài liệu BA | Bản đóng gói đầu tiên chạy được từ checkout sạch. Lệnh phát cho A trả về đúng A dù UI đã chọn B. Có kết quả thử media và danh sách phụ thuộc còn thiếu. |
| 1 · T3–5 | Tích hợp F01–F08. UI hoàn thiện Overview, Camera, Motion, Presets và cấu hình controller. QA đối chiếu từng luồng Free. | Hợp đồng lệnh, phiên và lỗi đã chạy qua Tauri | Demo hai đường camera, điều khiển gimbal, tally, controller, preset và Companion. Có biên bản quy trình Updater, UI-01 và danh sách model chờ lab. |
| 2 · T6–7 | Media triển khai F09 rồi P01. React dựng Live View, lưới 4/9 và OSD. | Định danh nguồn đã ổn định, đã chọn cách dựng hình | Có log từng nguồn, AT-P01 và UI-02. Mất hình một ô vẫn điều khiển được máy đủ kết nối. |
| 3 · T8–10 | Lõi làm P05 rồi P04. Tích hợp triển khai P03 và P09 trên cùng đường định tuyến. QA đặt buổi lab riêng cho mỗi panel. | Có mapping bền vững, preset và khả năng Stop theo đích | AT-P05, AT-P04, phần điều khiển AT-P03, AT-P09 cho từng model và UI-03. Phần hình trên panel chuyển sang đợt 5. |
| 4 · T11–12 | Tích hợp P02 và P06. UI hoàn thiện xem trước, đọc lại và thử lại từng trường. | F01/F05 chạy ổn định, có camera đọc lại được giá trị | AT-P02, AT-P06 và phần Replicate của UI-04 có bằng chứng theo trường. |
| 5 · T13–14 | Media làm P07. Lõi và tích hợp làm P08. QA chạy ba tuyến xuất, panel có màn hình và nhóm recorder. | Chia sẻ frame đã chạy, có bộ thiết bị playout và ghi | AT-P07, AT-P08, phần hình AT-P03, phần Record của UI-04 và UI-06. Có clip thật sau Stop. |
| 6 · T15–16 | QA dẫn buổi diễn tập tổng thể, thử nâng cấp, đo tải, hồi quy khi tắt Pro và kiểm bộ cài. | Có build ứng viên, cấu hình lab và tiêu chí đo đã thống nhất | Báo cáo theo mã BA, ma trận tương thích, giới hạn đã biết, bộ cài kiểm lại trên máy sạch và quyết định phát hành của PO. |

**Đường phụ thuộc quyết định lịch.** F01 cung cấp binding và bảng khả năng cho P02/P06/P08. F02/F03/F04/F08 cấp đầu vào cho P05/P04. F09 cấp frame cho P01 và P07. P07 cấp RTSP cho phần hiển thị hình của P03. Đặt lịch lab Canon, UltraStudio và recorder ngay ở T1. Khi lab trễ, đội vẫn làm adapter mô phỏng, UI và test hợp đồng, đồng thời dời đúng ca phần cứng liên quan trên lịch nghiệm thu.

## 2. Hai tuần đầu và các quyết định phải chốt

| Thời điểm | Người chủ trì | Công việc cụ thể | Sản phẩm kiểm được |
|---|---|---|---|
| Ngày 1 | PO + QA | Mở ma trận 18 chức năng. Chốt camera/model đại diện cho đường IP, ATEM, lens khóa iris, zoom motor và camera có thể ghi. Đặt tên CAM 1/2/3 và input ATEM cố định cho các kịch bản. | Danh mục thiết bị có serial, firmware, người giữ, ngày mượn và ID ca cần dùng. |
| Ngày 1–2 | Tích hợp | Kiểm tra nguồn SDK, mẫu chính hãng, quyền tích hợp và phân phối theo adapter. Xin cấu hình, mapping, preset 4.2.0 cùng kết quả mong đợi từ người vận hành. | Bảng SDK/driver và trạng thái quyền. Bộ mẫu có bản sao nguyên gốc hoặc ghi ngày dự kiến nhận. |
| Ngày 2–4 | Lõi + UI | Khởi tạo React, Tauri và Rust. Chọn toolchain, chốt lockfile, tạo cửa sổ Overview và lệnh đọc snapshot. Cho hai adapter mô phỏng trả lời theo độ trễ điều khiển được. | Một checkout sạch tạo được desktop chạy độc lập. Log ghi commit, phiên bản công cụ, lệnh dev/build/test thực tế. |
| Ngày 3–6 | Media | Dùng feed có bộ đếm frame, hiển thị cùng nguồn ở hai cửa sổ, resize và chuyển DPI. So CPU/GPU, chi phí sao chép, thời gian tới frame đầu, khả năng đóng/mở mặt hiển thị. | Biên bản chọn thư viện nhận/giải mã, cách dựng hình với WebView2 hoặc bề mặt native, quyền đóng gói và vấn đề phải thử tiếp ở 9 nguồn. |
| Ngày 5–8 | Lõi + QA | Làm trễ phản hồi A, đổi chọn B, ngắt A, đổi phiên rồi gửi sự kiện cũ. Đóng/mở cửa sổ trong khi trạng thái mô phỏng đang đổi. | Test có thể lặp lại, log chỉ ra ID thao tác, phiên và trạng thái cuối đúng trên từng camera. |
| Ngày 8–10 | Trưởng kỹ thuật + PO | Duyệt kết quả thử, máy Windows tham chiếu, nguồn/profile cần đo, ma trận lab, phương án bộ cài thử và backlog theo đợt. | Chốt người xử lý, ngày quyết định và tác động lịch của mỗi mục còn mở. QA phát hành bản thử nội bộ đầu tiên. |

## 3. Thiết kế phần mềm và hợp đồng tích hợp

| Thành phần / chủ trì | Phần phải xây | Kiểm chứng ở ranh giới |
|---|---|---|
| Danh mục thiết bị / Rust | Tách danh tính vật lý, Camera ID, endpoint, NIC và phiên kết nối. Binding của một CAM có thể chứa camera IP và gimbal APC-R. Profile mô tả trường, đơn vị, miền, bước, quyền đọc/ghi và nguồn feedback. | DHCP đổi IP cần đối chiếu lại danh tính. Thiết bị khác nhận IP cũ phải yêu cầu gán lại. Gimbal rời đường truyền vẫn giữ trạng thái riêng của camera. |
| Định tuyến / Rust | Nhận nguồn UI, gamepad, Remote, Companion hoặc panel. Giải đích một lần, giữ phiên/binding lúc phát, kiểm capability và quyền từng trục rồi gọi adapter. Mỗi thao tác nhóm giữ kết quả theo đích và trường. | Khi binding thay giữa lúc xếp hàng, hủy lệnh cũ hoặc báo đích đã đổi. Phản hồi muộn chỉ cập nhật giao dịch gốc. |
| Adapter / tích hợp | Mỗi loại có kết nối, nhận dạng, đọc khả năng, gửi lệnh, quan sát trạng thái, Stop nếu hỗ trợ và đóng phiên. Quy đổi timeout, offline, từ chối, thiếu khả năng thành kết quả chung. | Adapter mô phỏng tạo phản hồi trễ, trùng, sai phiên, mất kết nối trước/sau gửi. Adapter thật phải ghi giá trị thiết bị đọc lại được và thời gian. |
| Cầu nối / Tauri | Cung cấp lệnh đọc snapshot, cập nhật binding, gửi thao tác và đăng ký sự kiện. Rust giữ trạng thái vận hành xuyên suốt vòng đời cửa sổ. | Cửa sổ đăng ký sự kiện, đệm tạm, lấy snapshot kèm mốc thứ tự rồi áp sự kiện mới hơn. Khi phát hiện khoảng trống, lấy lại snapshot. |
| Hiển thị / React | Tổ chức state theo CAM/phiên, controller, cue và từng tuyến xuất. Tách lựa chọn UI, Program/Preview, trạng thái media và transport. Dùng tên đích trong nút Stop và lỗi tại chỗ. | Tải lại cửa sổ khi recorder đang ghi. “Chưa xác nhận” tồn tại tới khi nhận feedback hợp lệ. |
| Media / Windows | Quản lý phiên nhận theo nguồn/profile, chia frame tới Live View, Multi View và output. Giới hạn hàng đợi theo đích hiển thị, giữ timestamp, đếm frame rơi và giải phóng decoder khi hết nơi sử dụng. | Ngắt một consumer hoặc làm chậm một nguồn. Các cửa sổ và tuyến khác tiếp tục. Sau chu kỳ mở/đóng, số phiên và tài nguyên quay về mức hợp lý đã đo. |

**Hợp đồng IPC đề xuất** để FE, Rust và QA có thể phát triển song song.

| Bản ghi | Trường chính | Quy tắc xử lý |
|---|---|---|
| Yêu cầu | operation_id, nguồn/controller, danh sách CAM/thiết bị đã chốt, hành động, tham số | UI nhận mã để theo dõi. Rust tái kiểm quyền và khả năng trước khi gửi. Với group REC, lưu danh sách tham gia của thao tác. |
| Kết quả theo mục | operation_id, đích, trường, giá trị yêu cầu, giá trị thực, trạng thái, lý do | Phân biệt chờ gửi, đã gửi, đã xác nhận, bỏ qua, từ chối/lỗi và chưa xác nhận. Sau timeout khi có thể đã thực thi, truy vấn trạng thái trước khi cho thử lại. |
| Sự kiện | định danh vật lý, session_id, số thứ tự, thời gian, loại thay đổi, payload | Bỏ bản tin trùng hoặc cũ trong cùng phiên. Chặn bản tin từ phiên cũ trước khi cập nhật UI. |
| Cấu hình | phiên bản schema, binding, mapping, profile, preset, cấu hình cue, NIC và tuyến đã chọn | Kiểm hợp lệ trước khi thay bản đang dùng, lưu nguyên tử và giữ bản sao khi nâng schema. Sau khởi động lại, đọc trạng thái thực trước khi hiển thị REC hay cho phát chuyển động. |

## 4. Backlog chức năng nền

Mỗi dòng là một gói việc dọc gồm adapter/lõi, màn hình thao tác và ca hồi quy. QA thực hiện trên bản đóng gói và ghi model/profile cho từng nhánh đã thử.

| Mã / chủ trì | Trình tự thực hiện | Ca hoàn thành và bằng chứng cần giữ |
|---|---|---|
| F01 · Tích hợp camera | Scan hoặc nhập IP, pairing, nhận diện, gán CAM. Thêm nhánh Blackmagic qua switcher/input. Đọc khả năng rồi bật iris/WB tương ứng trong Camera. | Ghi giá trị ban đầu, đổi iris ở cả đường IP lẫn ATEM, đọc lại đúng CAM. Thử sai credentials, mất mạng và chọn CAM khác lúc đang chờ. |
| F02 · Tích hợp gimbal | Cấu hình APC-R/APC-R Mini qua USB, xác nhận kết nối LAN và liên kết gimbal. Gán trục, tốc độ, trạng thái cần và lệnh nhả/Stop cho CAM. | Quay đúng trục và dừng khi nhả. Tháo liên kết gimbal khi APC-R online. Lưu telemetry và video đối chiếu chuyển động. |
| F03 · Lõi input | Nhận diện gamepad, hiệu chỉnh trục/deadband, map nút và lưu theo thiết bị. Khi reconnect khôi phục mapping, chờ input mới. | Rút khi đang pan, cắm lại và kiểm mapping, đích và trạng thái dừng. Thử cần ở vùng deadband. |
| F04 · Tích hợp Remote | Hỗ trợ Direct/Glue theo model, map encoder/joystick/nút, cấp feedback nút/OLED theo khả năng. | Chạy từng Middle Remote và Remote Pro có trong lab. Đối chiếu CAM trước/sau đổi mapping; lưu ảnh feedback và log input. |
| F05 · Tích hợp ATEM | Ghép switcher/input với CAM, đăng ký Program/Preview, hiển thị tally trên Overview/Live View. | Chuyển Preview rồi Program khi UI đang chọn máy khác. Đối chiếu monitor ATEM và nhãn PGM/PVW; ngắt switcher phải đánh dấu trạng thái cũ. |
| F06 · Kỹ thuật viên lab | Viết quy trình bàn giao dùng Middle Updater riêng. Xác nhận model, serial, phiên bản và cấu hình đầu vào. Đóng ứng dụng, cập nhật bằng USB, mở lại và kiểm tra. | Lưu phiên bản trước/sau, đúng serial, trạng thái kết nối, cấu hình và một phép điều khiển sau khi thiết bị khởi động lại. |
| F07 · Tích hợp Companion | Nhận TCP, phân tích action và ID, chuyển vào router chung, trả feedback và đọc lại trạng thái khi reconnect. | Gọi preset và REC thử nghiệm đúng đích từ Companion. Đối chiếu log nhận, transport và feedback sau khi mở lại kết nối. |
| F08 · Lõi preset | Lưu theo CAM và slot, chọn nhóm thành phần khi recall, kiểm khả năng model, cung cấp Recall/Stop từ UI và Companion. | Save, đổi góc/thông số, recall một phần rồi Stop. So giá trị trước/sau theo nhóm và xác nhận các trường ngoài lựa chọn được giữ. |
| F09 · Media | Dựng Live View một nguồn, chọn profile, hiển thị mất feed/reconnect và OSD nét/phơi sáng. Lập ca riêng cho RTSP, SRT listener, MJPEG/HTTP, RTP/UDP và JPEG polling. | Với từng transport, lưu profile và kết quả nhận, ngắt, khôi phục. Ngắt riêng video khi vẫn điều khiển được iris; bật OSD và đối chiếu thông số ghi của camera. |

## 5. Backlog Pro và ca nghiệm thu trên thiết bị

### P01 · Multi View — đợt 2

1. Media nối bộ quản lý frame F09 với lưới 2×2 và 3×3. Mỗi ô giữ CAM, profile, nhãn, timestamp frame cuối và trạng thái nhận hình.
2. UI triển khai WF-P01. Phân biệt ô active, viền tally, REC và lỗi media. Scope, LUT, refresh và preset lấy CAM của ô thao tác.
3. **AT-P01.** Chạy cả hai layout, chọn CAM 1, ngắt feed ô 3, gọi preset ô 4. Xác nhận chỉ CAM 4 nhận lệnh, các ô khác còn cập nhật. Lưu clip lưới, log preset, FPS và khung rơi từng ô.

### P02 · ATEM Link — đợt 4

1. Tích hợp ghép danh tính switcher/input với CAM có profile. Chuyển đổi đơn vị và bước iris/WB. Đánh dấu nguồn thay đổi và giá trị đang chờ để chống phản hồi lặp giữa hai phía.
2. UI triển khai WF-P02 trên trang Camera. Hiện lý do với generic VISCA thiếu profile. Khi mất phiên, đánh dấu dữ liệu cũ và đọc lại trước khi bật đồng bộ.
3. **AT-P02.** Đổi iris từ panel, đổi WB từ camera, thử giá trị bị lượng tử hóa. Hai phía hội tụ về giá trị camera chấp nhận, lưu lượng trở về mức nền. Tắt Link và chuyển Program để chứng minh tally còn hoạt động. Lưu log hai chiều cùng giá trị cuối.

### P03 · Panel VISCA over IP — đợt 3 và 5

1. Tích hợp endpoint nhận từ panel trên NIC đã chọn. Tách phiên panel khỏi adapter gửi VISCA tới camera. Định tuyến PTZ, Stop, enquiry và feedback theo đích UI/Companion. Ánh xạ Blue Gain sang WB, Red Gain sang Tint theo BA.
2. UI triển khai WF-P03 với NIC, cổng thực, trạng thái listener, peer, lệnh cuối và CAM. Ở đợt 5, nối ONVIF discovery với URI RTSP thực của P07.
3. **AT-P03.** Giữ/nhả joystick ở A, chuyển B qua Companion rồi phát input mới. Kiểm mất panel, cổng bị chiếm, feedback và Stop đúng đích. QA ghi hai kết quả riêng cho điều khiển và cho discovery/xem hình trên panel có màn hình.

### P04 · Automations — đợt 3, sau P05

1. Lõi lưu cue theo CAM. Preset Sequence có 7 bank, thứ tự slot, thời gian giữ và tốc độ. Zoom Loop có hướng đầu, tốc độ, thời gian vòng tới 60 giây và thời gian nghỉ. Camera Shake có biên độ, tốc độ, các trục pan/tilt/roll/zoom và kiểm APC-R.
2. Dùng lịch theo đồng hồ đơn điệu cho từng CAM. Start từ UI/Companion, hiển thị bước và thời gian còn lại theo WF-P04. Stop hoặc thao tác tiếp quản hủy bước đang chờ. Mất phiên thì dừng lịch tại trạm, gửi Stop/đọc lại khi kết nối cho phép.
3. **AT-P04.** Chạy sequence A và zoom loop B. Stop A giữa chuyển slot và kiểm B chạy tiếp. Thử Shake trên gimbal, thiếu APC-R, thiếu motor và reconnect. Chỉ Start mới được chạy lại cue. Giữ log thời điểm hủy và lệnh cuối từng CAM.

### P05 · Multi-Operator — đợt 3

1. Lõi lưu controller, operator, chế độ Master/Fixed ID và mapping. Master lấy CAM đang chọn khi nhận input mới. Fixed giữ binding riêng; nút đổi CAM trên remote chỉ thay đích của remote đó.
2. Theo dõi chủ sở hữu theo cặp CAM/trục. Khi tranh quyền, giữ nguồn hiện hành đến lúc nhả hoặc tiếp quản rõ ràng. WF-P05 hiển thị nguồn cũ, nguồn mới, trục và đích. Dừng chuyển động trên đích cũ trước khi chuyển quyền.
3. **AT-P05.** A pan CAM 1, B zoom CAM 2. Đổi active trên UI, rút A rồi cắm lại. Đối chiếu B liên tục, mapping A phục hồi và CAM 1 chỉ chạy sau input mới. Lặp với hai nguồn giành cùng trục; lưu thứ tự cấp, từ chối, nhả và chuyển quyền.

### P06 · Replicate Settings — đợt 4

1. Từ Camera, chọn nguồn, đích và trường. Lõi đọc giá trị, đơn vị, chế độ auto/manual và capability từng máy; WF-P06 hiện bảng xem trước, lý do bỏ qua và lựa chọn làm tròn.
2. Khi xác nhận, chốt snapshot. Nếu nguồn thay đổi làm sai bản xem trước, yêu cầu xem lại giá trị trước khi áp. Quy đổi ISO/gain hoặc góc/thời gian shutter cần hiệu chuẩn hoặc frame rate phù hợp. Ghi và đọc lại từng trường, giữ kết quả cho lần thử lại.
3. **AT-P06.** Dùng nguồn WB 5600 K, iris và shutter. A đủ khả năng, B khóa iris, C rớt mạng giữa lúc gửi. So báo cáo với readback từng đích. Khi C online, chỉ retry trường đã chọn trên C. Lưu bảng trước/sau và xác nhận look bằng hình.

### P07 · Video Output — đợt 5

1. Media thêm lựa chọn theo Live View hoặc khóa CAM. Đọc mode đích hỗ trợ, chốt kích thước/FPS/pixel format và cách hiển thị mất nguồn. Dùng chung frame khi cùng nguồn/profile.
2. Triển khai display Windows toàn màn hình cho HDMI, UltraStudio có playout cho SDI và dịch vụ RTSP cho OBS/panel. WF-P07 hiển thị nguồn, tên display/thiết bị hoặc URI thực, mode và lỗi theo tuyến.
3. **AT-P07.** Chạy ma trận 3 đầu ra × 2 chế độ nguồn, dùng hình chuyển động có số frame. Đổi active, kiểm đúng nguồn/tỉ lệ/mức màu/trễ/khung lặp tại từng đầu nhận. Rút HDMI, ngắt client RTSP và kiểm Live View. Ghi EDID/mode, model/driver, cấu hình OBS, ảnh hoặc clip ở đầu nhận.

### P08 · Record Center — đợt 5

1. Tích hợp adapter camera, master ATEM, switcher phụ và HyperDeck. Đọc transport, media, dung lượng/thời gian còn lại theo khả năng. Lưu arm theo thiết bị, hai chiều đồng bộ UI → master và master → nhóm, chống phát lại sự kiện của chính thao tác.
2. Chốt tập đích mỗi lần Start/Stop nhóm, cho transport riêng trên thiết bị disarm. WF-P08 hiện số đã ghi, lỗi, chưa xác nhận và chi tiết từng hàng. Mất phản hồi sau Start thì truy vấn transport trước khi cho thử lại.
3. **AT-P08.** Arm một deck và switcher phụ, disarm deck khác, bật ghi camera. Chạy từ UI rồi lặp từ master ATEM. Kiểm deck disarm còn idle và dùng được ghi riêng. Tạo ca đầy media, mất mạng sau Start, mở lại cửa sổ khi đang ghi. Sau Stop đối chiếu clip trên từng thiết bị với biên bản thao tác.

### P09 · Panel Canon XC — đợt 3

1. Tích hợp endpoint XC, discovery, đăng ký thủ công và quản lý phiên. WF-P09 hiển thị danh tính camera ảo CR-N400 để đăng ký, địa chỉ/cổng và CAM/gimbal vật lý đang điều khiển.
2. Dịch joystick, zoom, focus, exposure và feedback theo khả năng. Khi đổi đích lúc giữ cần, dừng đích cũ và chờ input mới. Hiển thị riêng trường hợp panel còn online nhưng CAM offline.
3. **AT-P09.** Tạo hai biên bản độc lập cho RC-IP300 và RC-IP1000. Trên mỗi model thử discovery, nhập IP/cổng, điều khiển từng nhóm, nhả cần, đổi đích khi đang di chuyển và reconnect. Ghi firmware panel, camera, APC-R nếu dùng và bằng chứng chuyển động.

## 6. Thiết lập lab, mạng và giao diện

**Bố trí lab.** QA chuẩn bị máy dev và máy Windows sạch, switch/NIC điều khiển có ghi sơ đồ nối, ít nhất hai camera cho hồi quy đồng thời, nguồn thứ ba cho cue độc lập và đủ 4/9 feed phân biệt được bằng số frame. Với AT-P06, chuẩn bị một nguồn và ba đích có trạng thái A/B/C như mô tả. Ghi rõ nguồn thật, nguồn phát lại và nguồn mô phỏng. Đối với AT-P08, đặt lịch có master, switcher phụ, hai deck và camera ghi được. Chuẩn bị media thử có thể tạo trạng thái đầy, màn HDMI thứ hai, UltraStudio playout, monitor SDI và OBS. Kỹ thuật viên xác nhận từng tuyến bằng đường dây thực trước buổi nghiệm thu.

| Dịch vụ | Việc cấu hình trên Windows | Cách kiểm tại lab |
|---|---|---|
| Companion / Glue | Listener TCP tham chiếu 11580 / 11581. External API 11584 là mục xác minh riêng. | Ghi NIC, peer và cổng thực. Thử reconnect Companion trên 11580 và đối chiếu feedback. |
| APC-R | Đối chiếu mDNS UDP 5353 và dấu vết engine UDP 11582 với thiết bị. | Kiểm discovery, nhận diện serial, LAN và liên kết gimbal sau cấu hình USB. |
| VISCA | UDP 52381 tham chiếu cho panel gửi đến trạm và cho nhánh trạm điều khiển camera. | Thử đúng hướng, đúng NIC và bind khi cổng đang dùng; ghi cổng thực trên UI. |
| Hình cho panel | ONVIF tham chiếu 11585–11594, RTSP tham chiếu 8554 với đường dẫn /live. | Ghi cổng thực, URI công bố và transport media đã thương lượng. Phát hình tới cả OBS và panel tương thích. |
| Canon XC | Endpoint đăng ký thủ công tham chiếu 8085. | Kiểm discovery và đăng ký IP thủ công với từng model, lưu thông tin phiên. |
| ATEM / HyperDeck | Chọn adapter theo SDK/giao thức và firmware đã duyệt. | Ghi hướng kết nối, peer, NIC, phiên bản SDK/driver và cổng quan sát được qua phiên lab. |

**Checklist giao diện.** FE dựng điều hướng và cửa sổ dựa trên BA mục 9–10. Mỗi P có một màn khớp WF cùng số. Dùng chữ cho CAM, PGM/PVW, REC, lỗi và trạng thái chưa xác nhận. Giữ thứ tự tab, tên truy cập cho nút glyph, vùng bấm Stop và focus khi đóng flyout. QA kiểm các ca sau trên cùng build với ca nghiệp vụ.

| Ca | Màn / đợt | Thao tác và dấu hiệu đạt |
|---|---|---|
| UI-01 | Overview / 1 | Hai máy cùng model, một thiếu ảnh, một offline. Nhận diện đúng CAM/tên, glyph dự phòng, trạng thái chữ. Click và bàn phím mở đúng máy. |
| UI-02 | Multi View / 2 | Lưới 9 ô, CAM 1 Program, CAM 2 active, cả hai ghi. Ngắt hình CAM 1. Danh tính, active, tally và REC vẫn đọc riêng; preset trên CAM 2 tới đúng máy. |
| UI-03 | Automations, Multi-Operator / 3 | Chạy cue, gây tranh quyền. Đọc được cue/CAM/chủ trục. Tab tới Stop và dừng đúng cue bằng bàn phím. |
| UI-04 | Replicate, Record Center / 4–5 | Trường bị khóa và recorder đầy có lý do, kết quả và phạm vi retry tại đúng hàng. Chỉ đích xác nhận ghi hiện REC. |
| UI-05 | Toàn ứng dụng / 6 | Lặp ở scale 100%, 150%, 200%, cửa sổ hẹp, video gần trắng/gần đen. Kiểm nhãn CAM/tally/REC, lỗi, focus, Stop, vùng cuộn và tên truy cập bằng trình đọc màn hình. |
| UI-06 | Panel, Video Output / 5 | Đổi nguồn xuất, ngắt panel, mở/đóng flyout bằng phím. Đọc được endpoint thực, nguồn và đích lỗi, focus trở về nút mở. Đối chiếu trạng thái phát tại trạm với quan sát ở đầu nhận. |

## 7. Chiến lược kiểm thử và diễn tập cuối kỳ

**Trình tự cho từng gói việc.** Dev chạy unit test các quy tắc định tuyến, lượng tử hóa, phân quyền và chuyển trạng thái. QA chạy adapter mô phỏng có thể điều khiển thứ tự, độ trễ và mất phản hồi. FE và QA chạy qua UI thật với Tauri và các adapter đó. Sau cùng tích hợp chạy trên thiết bị thật từ bản đóng gói. Ghi riêng kết quả mô phỏng và kết quả lab để có thể xác định chính xác model, firmware và mode đã được kiểm.

| Lỗi cần tạo có chủ đích | Quan sát bắt buộc | Căn cứ để đóng lỗi |
|---|---|---|
| IP đổi hoặc IP cũ nay thuộc camera khác | Binding chưa xác minh lại, lệnh chờ, tên thiết bị trên UI | Không có lệnh sang camera thay thế. Log chứng minh thiết bị cũ được nhận lại bằng danh tính. |
| Rút controller giữa pan; ngắt panel khi đang giữ cần | Chủ trục, đích cũ, timestamp Stop, khả năng gửi Stop trên đường còn sống | Chỉ trục liên quan được giải phóng. Nếu mất đường truyền, ghi rõ trạng thái chưa biết và kiểm Stop khi phục hồi. |
| Mất switcher trong khi chỉnh iris hoặc ghi | Tally, Link, giá trị camera và transport từng đích | Reconnect đọc trạng thái mới; không tạo vòng lặp shading hay phát lại lệnh ghi cũ. |
| Mất feed, rút output hoặc dừng client RTSP | Frame cuối, trạng thái control, lỗi từng ô/tuyến và nguồn khác | Lỗi đúng phạm vi; ghi lại thời gian có hình sau phục hồi. |
| Đóng cửa sổ; khởi động lại ứng dụng | Snapshot, khoảng trống sự kiện, cue cũ, transport thật | Cửa sổ lấy lại trạng thái. Sau restart, xác minh binding và recorder; cue chờ Start mới. |

**Diễn tập theo BA mục 7.** QA chỉ định một người vận hành và một người đối chứng tại thiết bị. Dùng cùng một build và lưu trục thời gian chung cho các bước sau.

1. Gán CAM, ghép APC-R và input ATEM, đổi iris/di chuyển rồi đọc lại. Mở Multi View và đối chiếu tally với monitor.
2. Chỉnh nguồn mẫu qua ATEM Link. Replicate WB/iris sang các đích, ghi trường bỏ qua và kiểm hình trên Multi View.
3. Gán gamepad A và remote B ở Fixed ID. Chạy cue trên máy thứ ba, lần lượt dùng panel VISCA/Canon. Đổi active trên UI và kiểm đích thực của từng operator.
4. Khóa output vào một CAM, arm nhóm recorder, Start ghi. Cut sang camera khác. Kiểm nguồn tại đầu nhận và trạng thái từng recorder.
5. Ngắt riêng video một máy rồi phục hồi. Dừng cue, dừng ghi, mở clip đối chứng. Tổng hợp sai lệch bằng mã thao tác và thời điểm. Tắt cờ Pro, chạy lại F01–F09 trên cùng build.

**Đo hiệu năng.** Trước khi đo, QA và PO ký nhận CPU/GPU/RAM, Windows/driver, NIC, profile codec, độ phân giải/FPS, số nguồn, thời lượng làm nóng, thời lượng lấy mẫu và ngưỡng từng chỉ số. Chạy hai lượt tải 4 và 9 nguồn trong khi P07 xuất hình, hai CAM nhận điều khiển và P08 nhận REC. Gắn timestamp lúc Rust nhận input và khi có feedback tương ứng để tính p95 cho lệnh có xác nhận; ghi riêng timeout và cỡ mẫu. Thu FPS/khung rơi theo ô, độ trễ đầu ra bằng hình đếm frame, CPU/GPU/VRAM và thời gian chạy. Lưu số thô cùng điều kiện thử. Nếu chưa duyệt ngưỡng, kết quả có trạng thái “đã đo, chờ đánh giá”.

## 8. Dữ liệu 4.2.0, build và phát hành

1. **Chuẩn bị mẫu di trú.** QA lập danh sách cấu hình 4.2.0 theo phiên bản và máy nguồn. Ghi binding, Camera ID, mapping controller, preset/slot, nhóm recall và kết quả một thao tác trên bản cũ. Làm việc trên bản sao.
2. **Xây đường nhập.** Sau khi biết định dạng thực, lõi ánh xạ sang schema mới, kiểm trùng ID, trường lạ, model thiếu và tham chiếu bị mất. Cho xem kết quả nhập theo mục. Khi lỗi giữa chừng, giữ cấu hình vận hành trước đó. Thử nhập lại cùng mẫu để kiểm trùng.
3. **Kiểm sau nâng cấp.** Khởi động lại, nối đúng phần cứng, thử các binding/mapping và recall đã ghi ở bước 1. Đối chiếu giá trị và camera nhận lệnh. Khi chưa có mẫu thật, QA để ca nâng cấp ở trạng thái chờ mẫu.
4. **Build lặp lại được.** Người phụ trách Windows ghi commit/tag, kiến trúc, phiên bản Rust/Node/trình quản lý gói/Tauri, lockfile, compiler, WebView2, SDK media và driver thực dùng. Từ checkout sạch, cài phụ thuộc theo lockfile, kiểm tra Rust/React, chạy test và gọi lệnh đóng gói đã chốt ở đợt 0. Lưu lệnh và log thực tế cùng build ID.
5. **Cài trên máy sạch.** Ghi phiên bản Windows và các runtime đã có, cài artifact đúng kiến trúc, chạy độc lập, mở Overview, gọi Rust, điều khiển thiết bị thử, lưu và mở lại cấu hình. Thử máy thiếu phụ thuộc media/driver để kiểm thông báo và đường khôi phục. Đối chiếu quyền phân phối trước khi đưa thư viện vào bộ cài phát hành.
6. **Phát hành và phục hồi bản trước.** Đóng gói checksum, hướng dẫn cài phụ thuộc, danh sách tổ hợp đã thử, giới hạn, hướng dẫn xuất/sao lưu cấu hình và bản build trước đã kiểm. Trên máy thử, sao lưu cấu hình, nâng bản, kiểm smoke test, sau đó diễn tập quay về bộ cài cũ cùng bản sao cấu hình tương ứng. Ghi kết quả trước khi mở phân phối.

## 9. Quyết định, rủi ro và điều kiện ký bàn giao

| Mục cần quyết định | Chủ trì / thời điểm | Bằng chứng để chốt | Cách xử lý khi còn mở |
|---|---|---|---|
| Quyền dùng mã, SDK, logo và thư viện media | Trưởng kỹ thuật + PO / trước tích hợp và trước phát hành | Danh mục thành phần, phiên bản, quyền sử dụng/phân phối, phương án cài driver | Tiếp tục hợp đồng adapter và mô phỏng. Hoãn đóng gói thành phần chưa rõ quyền. |
| Pipeline media và playout | Media / thử T2, xác nhận T7 và T14 | Kết quả chia frame, tải 4/9 nguồn, mode thật và hình tại ba đầu nhận | Khoanh vùng theo transport, decoder hoặc output; lặp đúng tổ hợp gặp lỗi. |
| Thiết bị và firmware | Tích hợp + QA / đặt trước T2, rà soát mỗi đợt | Danh sách mượn, driver, phiên lab cho cả hai Canon và nhóm recorder | Ghi ca chờ theo model. Công bố tương thích theo từng tổ hợp đã thử. |
| Dữ liệu cũ | QA + lõi / xin T1, chốt trước T15 | Mẫu thật và kết quả mong đợi trên 4.2.0 | Tách kết quả kiểm schema mới khỏi kết quả nâng cấp. PO xác nhận tác động lịch phát hành. |
| Ngưỡng hiệu năng | PO + QA + media / đề xuất T2, duyệt trước đo nghiệm thu | Máy tham chiếu, bộ nguồn, mode, thời lượng và giới hạn đã ký nhận | Báo số đo thực và điều kiện thử. Giữ kết luận đạt ở trạng thái chờ duyệt. |
| Bộ cài, ký, phân phối, kích hoạt Pro | PO + phụ trách Windows / bản thử T2, chốt trước bản phát hành | Quyết định kênh phát hành, định dạng bộ cài, chứng thư nếu áp dụng và phạm vi chức năng | Dùng cờ tính năng cho QA kiểm hai chế độ. Chính sách thương mại do PO quyết định riêng. |

**Mẫu biên bản dùng cho mỗi lần chạy**

| Build / commit | Mã F, AT hoặc UI | Model, firmware, driver, NIC, profile hoặc mô phỏng | Tiền điều kiện và thao tác | Kỳ vọng / thực tế theo CAM, trường hoặc tuyến | Log, ảnh, clip, số đo | Kết quả, lỗi, người xử lý, ngày thử lại |
|---|---|---|---|---|---|---|
| Điền khi chạy | Ví dụ AT-P08 | Ghi cả master và từng đích | Ghi cấu hình arm và nguồn Start | Ghi transport từng đích, đối chiếu clip sau Stop | Dẫn tới bằng chứng cùng build ID | Đạt / lỗi / chờ thiết bị / chờ tiêu chí |

**Quyết định cuối đợt 6.** QA tổng hợp 9 dòng F, 9 ca AT-P và 6 ca UI, đối chiếu đủ 9 wireframe. Trưởng kỹ thuật xác nhận build tái lập, kết quả phục hồi, kiểm thử cấu hình và số đo. Kỹ thuật viên trường quay xác nhận đầu nhận thật, chuyển động và clip. PO nhận danh sách lỗi, phạm vi hỗ trợ và quyết định phát hành hoặc trả về đợt sửa tương ứng. Các lỗi phát lệnh nhầm CAM, chuyển động tiếp diễn ngoài ý muốn hoặc báo REC sai phải được xử lý và chạy lại ca liên quan trước khi đề nghị đưa bản build vào vận hành.
