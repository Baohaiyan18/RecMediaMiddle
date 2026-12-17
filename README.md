# RecMediaMiddle

**[Chạy thử Middle Control Pro trên trình duyệt](https://baohaiyan18.github.io/RecMediaMiddle/)** · [![Trạng thái triển khai GitHub Pages trên main](https://github.com/Baohaiyan18/RecMediaMiddle/actions/workflows/deploy-demo.yml/badge.svg?branch=main)](https://github.com/Baohaiyan18/RecMediaMiddle/actions/workflows/deploy-demo.yml?query=branch%3Amain)

RecMediaMiddle mô phỏng cách vận hành một giàn camera nhiều máy trên Windows, từ gán bàn điều khiển và cân hình đến xuất chương trình và kiểm tra từng recorder đã ghi hay chưa.

**Có thể chạy ngay** bản demo HTML với chín màn hình Pro và thiết bị mô phỏng. Ứng dụng desktop nằm trong `desktop/`. Overview gọi lõi Rust qua Tauri để điều khiển chín camera mô phỏng và theo dõi kết quả theo CAM, phiên và mã thao tác.

## Chạy bản desktop trên Windows

Cài Node.js 24, Rust, bộ công cụ C++ cho Windows và WebView2. Từ thư mục `desktop`, chạy:

```powershell
npm ci
npm run tauri dev
```

Để kiểm thử và tạo bộ cài nội bộ:

```powershell
npm run build
cargo test --manifest-path src-tauri/Cargo.toml --locked
npm run tauri build -- --debug --bundles nsis
npm run test:desktop
```

Test desktop chạy file `src-tauri/target/debug/middle-control.exe` với profile WebView2 tạm. Có thể đặt `MIDDLE_CONTROL_EXE` trỏ tới file đã cài để chạy cùng kịch bản. Bộ cài debug nằm trong `src-tauri/target/debug/bundle/nsis/`. Xem các mục đã kiểm và điều kiện lab còn chờ trong [kế hoạch triển khai](./Ke-hoach-trien-khai-Middle-Control-Windows.md).

### Bàn thử thiết bị mô phỏng

Mở **Live View** để theo dõi CAM đang chọn hoặc **Multi View** để xem 4/9 nguồn. Bấm tên CAM để chọn. **Kiểu nhãn** chuyển giữa tên và serial. Nhãn tự đặt theo serial được giữ khi đổi bố cục trong cùng cửa sổ cho đến khi tải lại. Trong **Nguồn và OSD**, đổi nguồn, đặt nhãn, chọn 180p/360p, bật viền nét, zebra, LUT đơn sắc hoặc histogram. Profile lưu theo serial trong WebView2. Nút **Ngắt hình** chỉ ngắt video mô phỏng. Để thử preset, lưu slot ở phần điều khiển của CAM đó trước rồi gọi slot ngay trên ô hình. Bấm lại nút bố cục để đóng.

Trong **Controller và gimbal**, chọn thiết bị, operator, chế độ và trục rồi bấm **Gán controller**. Fixed ID giữ CAM đã gán. Master lấy CAM đang chọn khi gửi input mới. Mỗi CAM có một trục APC-R được cấu hình và một trục zoom riêng. Khi có tranh quyền, nút **Tiếp quản** dừng nguồn cũ và gửi ngay mẫu +50% từ nguồn mới.

Trong Overview, chọn CAM rồi mở các điều khiển dưới mục **Thiết bị mô phỏng**. Quét để xem serial và endpoint, ghép bằng mã `SIM`, chọn input ATEM để chuyển Program/Preview. Controller mô phỏng phát từng mẫu trục 100 ms. Rút controller hoặc tháo gimbal để kiểm tra dừng. Binding, mapping, các slot preset, bank cue và arm theo serial được lưu trong `simulation-v1.json` tại thư mục cấu hình ứng dụng.

Nút **Mở TCP mô phỏng** hiển thị cổng loopback được cấp cho phiên hiện tại. Mỗi lệnh là một dòng JSON UTF-8 kết thúc bằng LF. Client có thể gửi nhiều lệnh liên tiếp trên cùng kết nối. Gửi `{"command":"snapshot"}` để đọc CAM và session, sau đó dùng ví dụ `{"command":"act","id":1,"session":1,"action":{"type":"record","on":true}}` với session vừa đọc. Các action hỗ trợ là `record`, `recall` (slot, shading, position), `stop`, `start_cue` (bank 1–7), `stop_cue` và `panel_session` (xc, online). Đọc snapshot sau thời gian recall để lấy kết quả xác nhận. Giao thức này phục vụ kiểm thử tích hợp cục bộ.

Khi thử camera thật, xem [hướng dẫn theo driver và firmware](./docs/F01-kiem-thu-camera.md#mở-rộng-driver-ip-và-tích-hợp). ATEM Link cần Node.js trên PATH, video RTSP cần FFmpeg và đường Sony SDK cần các thành phần của Middle Control 4.2.0 cài trên máy.

### Thử các luồng Pro trên desktop

- **Automations** lưu cue theo CAM và bank. Với Sequence, lưu preset trước rồi nhập thứ tự như 1,2,1. Lưu cue trước khi Start. Nếu Start bị khóa, kiểm tra danh sách slot trống và chế độ Iris Auto cạnh nút. Bảng đánh dấu bước đang chạy khi thứ tự trong bank đang xem khớp với chuỗi đang phát. Dùng **Stop cue CAM** theo số máy để dừng riêng một cue đang chạy, kể cả khi đang chọn máy khác. Stop cue giữ các trục đang do controller khác điều khiển. Khi mở lại ứng dụng cần Start mới.
- **Panel mô phỏng** có hai phiên VISCA và Canon XC. Gán lại đích để nhả trục cũ. Companion có thể chuyển đích bằng action `panel_session` cùng ID và phiên CAM mới (`xc=false` cho VISCA, `xc=true` cho Canon, `online=true` để kết nối). Các nút phát mẫu điều khiển cục bộ. Kết nối panel vật lý và discovery còn mở.
- **ATEM Link** mô phỏng WB bước 100 K và iris nguyên. Bảng hiện nguồn thay đổi cuối của từng trường và giá trị camera xác nhận. Ví dụ, yêu cầu 5549 K từ panel cho kết quả 5500 K. Sau khi nối lại switcher, bật Link để đọc lại. **Replicate Settings** lấy CAM đang chọn làm nguồn. CAM 3 mô phỏng bước 10 cho mẫu số shutter. Kiểm bảng trước khi áp dụng. Nếu thay lựa chọn, bấm Xem trước để lập bản mới.
- **Record Center** lưu riêng hai công tắc đồng bộ, mặc định đều bật. Tắt **UI → ATEM Master** để Start từ UI chỉ ghi trên các máy đã arm. Tắt **ATEM Master → nhóm** để khóa Start/Stop nhóm từ Master. Vẫn có thể ghi riêng từng thiết bị. Xem danh sách đích trước khi Start. Stop từ UI giữ đúng phạm vi lúc Start kể cả khi thay đổi arm hoặc đồng bộ. Bật Đầy hoặc Mất phản hồi trước khi thử. Dùng Đọc lại khi chưa rõ transport. Bàn thử mô phỏng trạng thái, chưa tạo clip.
- Trong **Nguồn và OSD**, nhập URL HTTP(S) trực tiếp, không chứa thông tin đăng nhập hoặc token. Máy chủ cần cho phép CORS từ WebView2. Chọn MJPEG cho luồng JPEG liên tiếp hoặc bỏ chọn để lấy từng JPEG cách khoảng 250 ms. Giới hạn 8 MiB mỗi ảnh nén. URL chỉ dùng trong phiên và có trong snapshot Companion. Chọn Nguồn SIM để trở về mô phỏng.
- **Video Output** mở toàn màn hình trên display Windows đã chọn, dùng chung nguồn với Live View. Chọn theo Live View hoặc khóa CAM trước khi xuất. Nhấn Esc tại cửa sổ xuất để đóng. Đã có bài thử tự động trên một display. Đối chiếu tại đầu nhận vẫn cần lab.
- **Chi tiết VISCA / Canon XC / Video Output** mở bằng Enter. Nhấn Esc hoặc chọn Đóng để quay lại nút mở. Panel đã ngắt vẫn hiện đích cuối. Video Output hiển thị riêng màn hình đã chọn và màn hình Windows báo về từ cửa sổ xuất. Sau 3 giây thiếu phản hồi, trạm bỏ trạng thái cũ. Phản hồi chỉ xác nhận tại cửa sổ Windows.

### Phát RTSP cục bộ từ Video Output (Pro)

1. Cài riêng MediaMTX và FFmpeg có libx264. Đưa cả hai vào PATH hoặc đặt `MIDDLE_FFMPEG` trỏ đến ffmpeg.exe. Từ `desktop/`, chạy `mediamtx mediamtx-local.yml`. Cấu hình thử chỉ nghe TCP trên 127.0.0.1, cổng 8554. Các ứng dụng trên cùng máy có thể đọc luồng mà không cần mật khẩu.
2. Trong **Video Output**, chọn **Theo Live View** hoặc **Khóa CAM**, bấm **Phát RTSP**. Mở `rtsp://127.0.0.1:8554/live` qua RTSP/TCP ở đầu nhận cùng máy. Đầu ra dùng chung lựa chọn nguồn với cửa sổ toàn màn hình, phát H.264 640 × 360 với mục tiêu 25 FPS, không âm thanh và không có lớp OSD. Nguồn chậm có thể lặp khung. Khi ứng dụng báo mất hình, đầu ra chuyển sang đen.
3. Bấm **Dừng RTSP** để ngừng phát. Nếu mất MediaMTX, chạy lại dịch vụ rồi bấm **Phát RTSP**. Để kiểm tự động, dừng dịch vụ trước rồi chạy `node --test tests/rtsp-output.mjs`. Bài thử tự mở MediaMTX, dùng FFmpeg đọc lại màu từng nguồn và kiểm Live View sau khi ngắt. Chưa kiểm OBS hoặc panel qua LAN.

Để đo hình chuyển động, dừng relay rồi chạy `node --test tests/rtsp-motion.mjs` từ `desktop/`. Bài thử tự mở MediaMTX và giữ một đầu nhận FFmpeg qua ba bước theo CAM 1, theo CAM 2 và khóa CAM 1. Mỗi ảnh MJPEG 4:3 mang mã CAM, số thứ tự và một thanh di chuyển. Đầu nhận kiểm viền đen hai bên, mức xám, vị trí thanh và thứ tự ảnh. Mỗi bước bỏ 5 mẫu đầu rồi tính p50/p95 trên 30 khung từ lúc nguồn gửi đến lúc Node nhận đủ pixel giải mã. Các trường `repeated` và `skipped` lần lượt đếm khung lặp và số thứ tự bị bỏ qua. Phép đo bao gồm xử lý của đầu nhận trên cùng máy.

### Kiểm tra khi tắt Pro

Trong PowerShell, đặt `$env:MIDDLE_CONTROL_PRO='0'` trước khi mở EXE. Đóng ứng dụng, chạy `Remove-Item Env:MIDDLE_CONTROL_PRO` rồi mở lại để trở về mặc định bật Pro. Đây là cờ QA cho từng tiến trình. Khi tắt, mỗi controller dùng CAM đã gán, kể cả mapping Master đã lưu. Nhả cần trước khi chuyển sang controller khác. Gán lại sẽ lưu mapping Fixed ID của thiết bị đó. Các bài `npm run test:desktop` tự chọn chế độ cho từng tiến trình.

### Nhận video qua FFmpeg ngoài bộ cài

**Nhận trực tiếp trong ứng dụng.** Cài FFmpeg có hỗ trợ giao thức cần dùng vào PATH hoặc đặt `$env:MIDDLE_FFMPEG` trỏ tới đường dẫn đầy đủ của ffmpeg.exe trước khi mở EXE. Trong **Live View → Nguồn và OSD → URL video**, nhập một URL bên dưới rồi bấm **Nhận RTSP**, **Nhận SRT**, **Nhận RTP** hoặc **Nhận UDP**. Nút đổi theo URL. Có thể dùng khi tắt Pro. Chỉ nhập nguồn tin cậy, không kèm tài khoản hoặc token vì URL xuất hiện trong snapshot Companion.

- `rtsp://127.0.0.1:8554/live` nhận từ máy phát qua TCP.
- `srt://127.0.0.1:6000`, `rtp://127.0.0.1:6002` và `udp://127.0.0.1:6004` dùng IPv4 và cổng của trạm nhận MPEG-TS. Mở Live View trước khi phát. SRT dùng caller ở máy phát. RTP dùng payload 33 và cần chừa cổng kế tiếp cho RTCP.

Ứng dụng chạy FFmpeg cho mỗi CAM đang xem, chuyển hình sang JPEG 640 × 360 và dùng chung khung mới nhất giữa các cửa sổ. Profile 320 × 180 thu nhỏ tại giao diện. Khi mất hình, ứng dụng thử nối lại. Nếu báo thiếu FFmpeg, kiểm tra đường dẫn, khởi động lại ứng dụng sau khi đổi biến môi trường hoặc chọn **Nguồn SIM**.

**Dùng cầu nối HTTP riêng nếu cần.** Từ `desktop/`, dùng Node 24 chạy một lệnh cho mỗi nguồn.

```powershell
node media-bridge.mjs rtsp://127.0.0.1:8554/live
node media-bridge.mjs srt://127.0.0.1:6000
node media-bridge.mjs rtp://127.0.0.1:6002
node media-bridge.mjs udp://127.0.0.1:6004
```

Dán URL HTTP nội bộ mà lệnh in ra vào **Nguồn và OSD → URL video**, chọn **MJPEG** rồi bấm **Nhận HTTP**. Chỉ chia sẻ URL với người được phép xem hình vì URL có trong snapshot Companion. FFmpeg bắt đầu nhận khi có người xem. Nhấn Ctrl+C để dừng cầu nối.

Chạy `node --test tests/transports.mjs` với FFmpeg có libx264 và MediaMTX trong PATH hoặc đặt `MIDDLE_MEDIAMTX` trỏ tới mediamtx.exe. Cần cổng loopback 25800, 25802–25806 và 25810–25818. Khi cố ý dừng nguồn, FFmpeg có thể báo RTSP 404 hoặc thiếu dữ liệu H.264 cho tới khung khóa tiếp theo.

### Diễn tập và phục hồi cấu hình mô phỏng

Từ `desktop/`, chạy `node --test tests/rehearsal.mjs` để thử bốn CAM trên lưới 4 và 9 ô, hai controller, cue, panel, ghi nhóm và mất hình khi xuất toàn màn hình. Cần PowerShell 7 và bộ đếm GPU Engine, GPU Process Memory của Windows. Bài thử ghi trạng thái theo UTC, bộ nhớ GPU riêng và dùng chung theo tiến trình, cùng p95 của 40 lệnh WB tới CAM 2 mỗi lượt. Thời gian tính từ lúc Rust nhận lệnh đến khi ghi xác nhận, gồm 50 ms trễ mô phỏng. Bài thử dừng nếu không thấy xác nhận trong 1 giây. Dữ liệu lưu trong thư mục tạm, không tạo clip.

Trước khi đổi bản, đóng ứng dụng và chép `%APPDATA%\studio.recmedia.middlecontrol\simulation-v1.json` vào thư mục riêng cùng bản cài tương ứng. Nếu dùng `MIDDLE_CONTROL_SIM_DIR`, lấy file tại thư mục đã chỉ định. Khi quay lại, đóng ứng dụng, giữ riêng file mới, chép bản sao về đúng vị trí rồi mở bản cũ và kiểm tra CAM, mapping, slot trước khi recall. Bản sao này không chứa profile hiển thị của WebView2 hay URL nguồn trong phiên.

Để kiểm tra tự động với hai bản cùng định dạng `simulation-v1.json`, đặt `MIDDLE_CONTROL_PREVIOUS_EXE` và `MIDDLE_CONTROL_EXE` lần lượt trỏ tới hai file thực thi cũ và mới, mỗi file có WebView2Loader.dll đi kèm. Chạy `node --test tests/rollback.mjs`. Bài thử chỉ ghi dữ liệu trong thư mục tạm.

## Mở demo trên Windows

Clone kho, mở PowerShell trong thư mục dự án rồi chạy:

```powershell
Start-Process .\Middle-Control-Pro.html
```

Demo chạy trực tiếp trong trình duyệt. Bắt đầu ở **Multi View** để xem từng góc máy, sang **Replicate Settings** để thử sao chép thông số, rồi mở **Record Center** để xem kết quả theo từng đích. Nếu cần bộ công cụ phân tích, chạy `npm ci` để cài đúng phiên bản trong lockfile.

## Chín tính năng nền của Windows 4.2

| ID | Tính năng | Thao tác của người vận hành |
| --- | --- | --- |
| F01 | Điều khiển camera | Tìm camera qua Wi-Fi/Ethernet hoặc chọn input Blackmagic trên ATEM qua SDI/HDMI. Gán Camera ID, chỉnh iris/cân bằng trắng và đọc lại trên đúng máy. |
| F02 | Gimbal APC-R / APC-R Mini | Gán gimbal cho Camera ID, pan/tilt và nhả cần để dừng. Theo dõi riêng kết nối APC-R và liên kết gimbal. |
| F03 | Gamepad | Ghép tay cầm, gán trục/nút, chỉnh vùng chết và khôi phục mapping khi kết nối lại. |
| F04 | Middle Remote / Remote Pro | Chọn Direct hoặc Glue theo thiết bị, gán joystick/encoder và nhận phản hồi qua nút hoặc OLED khi phần cứng hỗ trợ. |
| F05 | ATEM tally | Ánh xạ input sang Camera ID để đèn Preview/Program phản ánh đúng nguồn trên switcher. |
| F06 | Firmware | Đóng Middle Control, nối thiết bị qua USB, dùng Middle Updater riêng rồi kiểm tra phiên bản và cấu hình sau cập nhật. |
| F07 | Bitfocus Companion | Gửi thao tác từ Stream Deck qua Companion theo Camera ID và nhận phản hồi khi gọi preset hoặc điều khiển ghi. |
| F08 | Preset | Lưu góc máy vào slot, chọn nhóm thông số cần gọi lại và dừng chuyển động khi cần. |
| F09 | Live View và OSD | Mở một feed, bật công cụ kiểm nét/phơi sáng và theo dõi riêng tình trạng hình với tình trạng điều khiển. |

## Chín màn hình Pro và hành vi đích trên desktop

| ID | Màn hình | Hành vi cần đạt khi tích hợp thiết bị |
| --- | --- | --- |
| P01 | Multi View | Ghép 4 hoặc 9 ô, xem tally/REC và gọi preset ngay tại ô. Nếu một nguồn mất hình, các ô còn lại tiếp tục hoạt động. |
| P02 | ATEM Link | Ghép input với camera có profile tương thích, đồng bộ iris/WB hai chiều và hiển thị giá trị máy thực nhận. |
| P03 | VISCA Controllers | Nhận lệnh PTZ từ bàn VISCA over IP và định tuyến tới camera/gimbal đã chọn. Panel tương thích có thể nhận hình qua RTSP. |
| P04 | Automations | Chạy Camera Shake, Zoom Loop hoặc Preset Sequence riêng cho từng máy. Stop, mất phiên hoặc tiếp quản bằng tay kết thúc chuỗi lệnh theo quy tắc của máy đó. |
| P05 | Multi-Operator | Cho nhiều người vận hành đồng thời. Controller ở chế độ Master theo máy đang chọn, còn Fixed ID giữ máy được gán. |
| P06 | Replicate Settings | Đọc camera mẫu, chọn trường và đích, áp dụng rồi đối chiếu kết quả từng trường trên từng máy. |
| P07 | Video Output | Xuất một ID cố định hoặc bám theo Live View tới màn hình/HDMI, SDI qua UltraStudio hoặc OBS qua RTSP. |
| P08 | Record Center | Kiểm tra media, arm/disarm từng đích, điều khiển riêng hoặc Start/Stop nhóm camera, HyperDeck và recorder ATEM. Theo dõi máy nào thực sự ghi. |
| P09 | Canon RC-IP | Đăng ký trạm với RC-IP300/RC-IP1000 qua XC, điều khiển joystick, zoom, focus và exposure. Dừng máy cũ khi chuyển đích. |

## Công nghệ và kiến trúc

| Phạm vi | Công nghệ | Vai trò |
| --- | --- | --- |
| Demo trong kho | <img src="docs/assets/html5-original.svg" width="22" height="22" alt=""> HTML5 · <img src="docs/assets/css3-original.svg" width="22" height="22" alt=""> CSS3 · <img src="docs/assets/javascript-original.svg" width="22" height="22" alt=""> JavaScript | Một tệp chứa giao diện, định dạng hiển thị và logic tương tác. |
| Công cụ phân tích | <img src="docs/assets/nodejs-original.svg" width="22" height="22" alt=""> Node.js · npm · rea-agents 7.1.0 | Phụ thuộc phát triển được khóa phiên bản trong package-lock.json. |
| Windows tham chiếu | <img src="docs/assets/dotnetcore-original.svg" width="22" height="22" alt=""> .NET 10 · XAML · Flyleaf/FFmpeg · Direct3D | Dấu vết trong bộ cài x64 cho thấy nền giao diện, giải mã và hiển thị hình. |
| Desktop theo thiết kế | <img src="docs/assets/react-original.svg" width="22" height="22" alt=""> React · <img src="docs/assets/tauri-original.svg" width="22" height="22" alt=""> Tauri · <img src="docs/assets/rust-original.svg" width="22" height="22" alt=""> Rust | React hiển thị trạng thái, Tauri nối cửa sổ với lõi, Rust quản lý phiên, quyền điều khiển và adapter. Thư viện media cho bản mới còn chờ thử nghiệm. |

![Luồng điều khiển. Mũi tên xanh đi từ React qua Tauri và Rust tới thiết bị. Mũi tên cam mang phản hồi về.](docs/assets/control-flow.svg)

Khi người dùng chỉnh iris trên máy A rồi chuyển sang máy B, lõi giữ Camera ID tại thời điểm phát lệnh. Kết quả đọc lại cập nhật máy A. Lệnh từ gamepad, Companion và panel cũng đi qua bộ định tuyến trong Rust.

## Cấu hình kết nối

1. **Chọn mạng và gán ID.** Chọn card mạng (NIC) nối tới thiết bị, tìm camera hoặc nhập IP, ghép đôi và nhập thông tin xác thực nếu model yêu cầu. Lưu danh tính vật lý, endpoint và Camera ID. Khi DHCP đổi IP, đối chiếu lại danh tính trước khi khôi phục cấu hình.
2. **Ghép camera, gimbal và switcher.** Cấu hình mạng APC-R qua USB. Kiểm tra cả APC-R trên LAN lẫn liên kết tới gimbal. Một Camera ID có thể đại diện cho camera IP và gimbal của nó. Với ATEM, ghép input với ID rồi thử Preview/Program.
3. **Gán nguồn điều khiển.** Chọn controller, chế độ Master/Fixed ID, trục và nút. Với panel mạng, khai IP trạm Windows nếu trạm đóng vai trò nhận lệnh. Chọn ID trước khi thử pan/tilt và nhả cần.
4. **Chọn đường hình và đích ghi.** Gán nguồn hình, transport và endpoint cho từng ID. Chọn nguồn cố định hoặc theo Live View, đích và format cho Video Output. Kiểm tra media rồi arm từng recorder trước khi thử Start/Stop.

### Endpoint và chiều kết nối

“Tham chiếu Pro” là cấu hình dùng để thiết kế bản Windows mới. Cổng media thực tế phụ thuộc endpoint và transport được thương lượng.

| Kết nối | Chiều kết nối | Địa chỉ, cổng và cách kiểm tra |
| --- | --- | --- |
| Camera IP | Windows → camera | Chọn NIC, IP và profile hãng. Với camera VISCA, mặc định UDP 52381. Thử chỉnh một thông số và đọc lại. |
| APC-R / discovery | Windows ↔ LAN thiết bị | mDNS dùng UDP 5353. Engine Windows còn dùng UDP 11582. Từng loại frame trên cổng này cần xác minh thêm. |
| Companion / Glue | Companion hoặc Glue → Windows | Nhập IP trạm. Companion dùng TCP 11580, Glue dùng TCP 11581. Kiểm tra lệnh và phản hồi theo ID. |
| External API | Client → Windows | TCP 11584 xuất hiện trong mã khởi động. Việc listener có phục vụ mặc định trên Windows còn cần kiểm thử. |
| Bàn VISCA | Panel → Windows | P03 dự kiến nhận VISCA qua UDP 52381. Trên panel khai IP trạm, trên trạm chọn camera đích. |
| ONVIF / RTSP cho panel | Panel → dịch vụ trên trạm | Dịch vụ ONVIF tham chiếu Pro dùng 11585, có thể chọn cổng rảnh tới 11594. URI hình tham chiếu là `rtsp://<IP-trạm>:8554/live`. Đối chiếu NIC và cổng đang dùng. |
| Bàn Canon XC | RC-IP300/1000 → Windows | Bật endpoint XC theo thiết kế P09. Dùng discovery hoặc đăng ký thủ công IP trạm và cổng tham chiếu 8085. Thử kết nối lại trên từng model. |
| ATEM / Blackmagic | Windows → switcher, sự kiện → Windows | Chọn switcher và ánh xạ input/Camera ID qua Blackmagic Switcher API. SDI/HDMI là đường vật lý tới camera. Kiểm tra tally trước khi bật đồng bộ shading. |
| HyperDeck / recorder ATEM | Windows ↔ recorder/switcher | Chọn thiết bị, kiểm tra firmware, transport, media và trạng thái arm. Cổng và discovery của adapter cần đối chiếu với SDK/firmware thực tế. |
| Live View | Hình từ camera → trạm | Bản tham chiếu có RTSP, SRT listener, MJPEG qua HTTP, RTP qua UDP và JPEG polling. Với SRT listener, cấu hình nguồn gọi tới trạm. Với HTTP/JPEG polling, trạm đọc URL của nguồn. |
| Đầu ra chương trình | Windows → màn hình / UltraStudio / client RTSP | Chọn màn hình HDMI hoặc thiết bị SDI và format, hoặc bật RTSP để OBS/panel mở URI. Kiểm tra hình ở đầu nhận. |
| Controller cục bộ / Updater | Thiết bị ↔ Windows | Cắm hoặc ghép gamepad, chọn Direct/Glue cho Remote theo model. Dùng USB và đối chiếu model/serial trước khi cập nhật APC-R. |

### Đường hình và đường ghi

```mermaid
flowchart LR
    C[Camera] -->|Video qua IP| V[Live View / Multi View]
    V -->|Nguồn cố định hoặc theo Live View| O[Video Output]
    O -->|HDMI hoặc SDI| M[Màn hình / UltraStudio]
    O -->|RTSP| B[OBS / panel]
    R[Record Center] -->|Start / Stop| D[Camera / ATEM / HyperDeck]
    D -->|Media và trạng thái REC| R
    classDef video fill:#123e4b,color:#fff,stroke:#52d5c5
    classDef record fill:#4b293b,color:#fff,stroke:#ff99ac
    class C,V,O,M,B video
    class R,D record
    linkStyle 0,1,2,3 stroke:#30aba7,stroke-width:2px
    linkStyle 4,5 stroke:#de718e,stroke-width:2px
```

Trạng thái **online**, **có hình** và **đang ghi** được theo dõi độc lập. Khi một ô mất video, kiểm tra endpoint và transport của feed đó. Khi lệnh REC thiếu phản hồi, đọc lại trạng thái recorder trước khi gửi lại.

## Tài liệu trong kho

| Tệp | Khi nào cần mở |
| --- | --- |
| [Demo tương tác](./Middle-Control-Pro.html) | Tải hoặc clone để chạy chín màn hình trong trình duyệt. |
| [Đặc tả nghiệp vụ và kỹ thuật](./BA-Middle-Control-Windows-Pro.md) | Tra ma trận tương thích, user flow, wireframe và ca nghiệm thu. Mục 6 ghi căn cứ cho từng cổng. |
| [Bàn giao Rust, React và Tauri](./Chuyen-giao-Middle-Control-Windows-Rust-React-Tauri.md) | Tra hợp đồng lệnh/sự kiện, thứ tự triển khai, quy trình build dự kiến và các quyết định còn mở. |
| [Hồ sơ phân tích Windows 4.2.0](./Middle-Control-4.2.0-REA-evidence.json) | Đối chiếu dấu vết tĩnh của mẫu tham chiếu với các giả định tích hợp. |

Biểu tượng công nghệ lấy từ [Devicon](https://github.com/devicons/devicon) theo [giấy phép đi kèm](./docs/assets/LICENSE-devicon.txt).
