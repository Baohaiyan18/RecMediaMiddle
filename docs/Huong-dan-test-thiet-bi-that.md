# Hướng dẫn kiểm thử trên thiết bị thật

Tài liệu này đi theo thứ tự từ dễ đến khó, từ chỉ đọc đến điều khiển có chuyển động. Mỗi phần ghi rõ cần chuẩn bị gì, bấm gì, kết quả đúng trông như thế nào và cần ghi lại gì khi lỗi. Chi tiết giao thức và bảng mã nằm trong [biên bản F01](./F01-kiem-thu-camera.md). Quy trình nạp firmware APC-R nằm trong [F06](./F06-Middle-Updater.md).

Không cần có đủ mọi thiết bị. Làm phần nào có máy thì ghi kết quả phần đó.

## 0. Chuẩn bị chung

### Máy tính

1. Windows 10/11 x64, có WebView2. Cài bản desktop từ `desktop/src-tauri/target/debug/bundle/nsis/Middle Control_0.1.0_x64-setup.exe`, hoặc chạy `npm run tauri dev` từ `desktop/`.
2. Ghi SHA-256 của bộ cài hoặc EXE đang dùng:

   ```powershell
   Get-FileHash "desktop\src-tauri\target\debug\middle-control.exe" -Algorithm SHA256
   ```

3. Cài thêm theo phần sẽ thử:
   - **Node.js 24 trên PATH** cho ATEM Link và ATEM hai chiều. Kiểm tra bằng `node --version`.
   - **Middle Control 4.2.0 bản gốc** (đã cài sẵn trên máy phân tích) cho Sony SDK và Savonar. Ứng dụng dùng `SonySDK` và `CrAdapter` trong `%LOCALAPPDATA%\Programs\Middle Control`.
   - **FFmpeg** nếu thử video RTSP. **VLC hoặc ffplay** nếu thử live RTP của Sony.
   - **Middle Updater** nếu thử nạp firmware APC-R.
4. **Đóng Middle Control gốc** trước khi thử APC-R V2 (cổng UDP 11582) và trước khi thử Sony SDK, trừ khi đang thử đường **Middle Control · TCP 11580/11584**, đường này cần ứng dụng gốc đang chạy.

### Mạng

1. Cắm máy tính và thiết bị vào cùng một switch, cùng mạng con. Không dùng địa chỉ link-local 169.254.x.x.
2. Nếu máy có nhiều card mạng, ghi tên card, IPv4 và tiền tố (ví dụ `192.168.10.20/24`).
3. Mở trang quản trị của từng thiết bị bằng trình duyệt để biết trước IP, model, firmware và serial trên nhãn.

### An toàn

- Thử ngoài giờ phát sóng, dùng thẻ nhớ thử và ô preset trống.
- Với PTZ, gimbal: dọn trống vùng quay, đứng cạnh nút nguồn hoặc nút dừng của thiết bị.
- Trước mỗi lần thay đổi, chụp ảnh màn hình máy hoặc ghi giá trị ban đầu để khôi phục.
- Khi ứng dụng báo **Chưa xác nhận được kết quả**, kiểm tra trên máy trước khi bấm tiếp. Ứng dụng không tự gửi lại lệnh.

### Biên bản

Với mỗi thiết bị, điền một bảng như sau (bản đầy đủ ở [F01 · Biên bản cho một lần thử](./F01-kiem-thu-camera.md#biên-bản-cho-một-lần-thử)):

| Mục | Giá trị |
|---|---|
| Ngày, người thử, SHA-256 EXE | |
| Hãng, model, firmware, serial trên nhãn | |
| IP thiết bị, card mạng và IPv4 máy tính | |
| Đường điều khiển và cổng | |
| Kết quả từng bước (Đạt / Lỗi / Không hỗ trợ) | |
| Thông báo lỗi nguyên văn, ảnh màn hình | |

Không ghi mật khẩu vào biên bản hay ảnh.

## 1. Thứ tự đề xuất

| Bước | Nội dung | Thiết bị cần |
|---|---|---|
| A | Thêm, lưu, gán CAM, tìm ONVIF, serial | Camera bất kỳ có ONVIF |
| B | VISCA: đọc, ghi, khôi phục, mất mạng | Camera VISCA over IP (PTZOptics, BirdDog, AIDA, Telycam, OBSBOT…) |
| C | Đọc trạng thái theo hãng | Camera từng hãng |
| D | Điều khiển panel Camera, Motion, Presets, Record Center | Camera từng hãng |
| E | Sony SDK và Savonar | Sony Alpha/FX/FR7/BRC-AM7 |
| F | ATEM Link và đồng bộ hai chiều | Switcher ATEM, tốt nhất có panel |
| G | Automations: chuỗi preset, Zoom Loop, Shake | Camera PTZ hoặc APC-R |
| H | APC-R: trạng thái, telemetry, điều khiển, firmware | APC-R và gimbal |
| I | Live View, Multi View | Camera có luồng HTTP/RTSP |
| J | Mất mạng, kết nối lại, đổi CAM | Làm kèm mọi bước trên |

Ưu tiên: một camera VISCA cho bước B, rồi Canon CR-N và Panasonic AW cho bước C và D.

## A. Thêm camera, ONVIF và serial

**Chuẩn bị.** Camera bật ONVIF, cùng mạng con.

1. Mở **Controllers → Cameras → Add by IP…**.
2. Mở **Kiểm tra mạng IPv4**, chọn card mạng. Bấm **Tìm camera ONVIF**.
   - Đúng: camera xuất hiện trong 3 giây với IP nguồn, có thể kèm UUID.
   - Ghi lại: thời gian phản hồi, IP, UUID. Nếu không thấy, ghi model và firmware. Bản mới đã gửi thêm probe `tds:Device` cho máy không khai báo `NetworkVideoTransmitter`.
3. Bấm **Add this camera**, chọn **Camera type** đúng hãng, bấm **Add**.
4. Bấm **Tìm camera ONVIF** lần nữa và thử nhập tay cùng IP. Đúng: chỉ có một bản ghi.
5. Chọn **Ghi serial camera**, nhập serial trên nhãn. Bấm **Đọc serial tại IP đã lưu**. Đúng: model, firmware, serial hiện ra và khớp nhãn.
6. Chọn **Gán CAM → CAM 1**. Đóng ứng dụng, mở lại. Đúng: IP, loại, serial và CAM 1 vẫn giữ nguyên.
7. Tắt camera, bấm **Kiểm tra lại ONVIF**. Đúng: báo không có phản hồi, bản ghi và CAM vẫn giữ.
8. Đổi IP trên camera (nếu được phép), bấm **Kiểm tra lại ONVIF**. Đúng: báo UUID ở IP mới, nút **Đối chiếu camera** chỉ mở khi serial đọc lại khớp. Nhập serial trên nhãn, xác nhận. Mở lại ứng dụng, kiểm tra IP mới và CAM 1.

Chi tiết các nhánh lỗi: [F01 · Kiểm tra phát hiện và kết nối lại](./F01-kiem-thu-camera.md#kiểm-tra-phát-hiện-và-kết-nối-lại).

## B. Camera VISCA over IP

**Chuẩn bị.** Biết camera dùng UDP 52381 (có header Sony) hay UDP 1259 (raw). Xem trang quản trị của máy.

1. **Add by IP…**, chọn **Generic VISCA over IP**, **Add**. Chọn card trong **Kiểm tra mạng IPv4**.
2. Bấm **Đọc VISCA**. Ghi mã hãng, model, ROM (dạng hex) và trạng thái bù sáng ngược.
3. Bấm **Bật** hoặc **Tắt bù sáng ngược**. Nhìn hình trên camera. Đúng: hình đổi, giá trị đọc lại khớp.
4. Bấm **Khôi phục bù sáng**. Đúng: trở về giá trị ban đầu.
5. Rút cáp mạng camera, bấm **Đọc VISCA**. Đúng: báo lỗi, nút ghi biến mất. Cắm lại, đọc lại. Đúng: không có lệnh nào tự chạy lại.
6. Mở panel **Camera** của CAM đã gán, chọn **VISCA · UDP 52381** hoặc **1259**, bấm **Đọc card mạng**, chọn card, tích **Đã đối chiếu IP và thiết bị**. Thử AF bật/tắt, WB, iris, gain, shutter, focus theo mã. Mỗi lệnh có đọc lại: đúng là thông báo "VISCA đã đọc lại đúng giá trị".
7. Mở **Motion**: thử Pan/Tilt − và +, **Dừng PT**, **Về giữa**, zoom theo vị trí. Đúng: mỗi lần bấm là một bước, camera dừng sau bước.
8. Mở **Presets**: lưu vào ô trống, xoay camera, gọi lại. Đúng: về đúng vị trí.

Ghi bảng trước, sau và sau khi khôi phục cho từng thông số theo [F01 · Kiểm tra điều khiển](./F01-kiem-thu-camera.md#kiểm-tra-điều-khiển).

## C. Đọc trạng thái theo hãng

1. Mở IP đã lưu trong **Controllers → Cameras**, chọn card mạng.
2. Chọn **Giao thức kiểm tra** đúng với máy, bấm **Đọc trạng thái camera**.
3. So từng trường hiển thị với màn hình hoặc trang quản trị của máy.
4. Rút mạng, đọc lại, ghi lỗi. Cắm lại, đọc lại.

| Hãng | Đường đọc | Cần đối chiếu |
|---|---|---|
| Canon CR-N / XF | Canon XC · HTTP 80 | Model, firmware, phơi sáng, WB, PTZ, chế độ nét |
| Canon EOS R | CCAPI · HTTP 8080 | Tên, firmware, serial. Bật CCAPI trên máy trước |
| Panasonic AW | AW CGI · HTTP 80 | Model (QID), phiên bản (QSV), zoom, focus, iris |
| Panasonic CX | P2 · TCP 49152 | Model, serial, nhập tài khoản P2 |
| LUMIX | CGI · HTTP 80 | Chế độ, pin, ghi hình |
| Blackmagic | REST · HTTP 80 | Sản phẩm, phiên bản, WB |
| Sony Alpha/FX/FR7 | Sony SDK (đọc dd.xml) | MAC, model, firmware, serial |
| Z CAM | HTTP 80 | Model, phiên bản |
| PTZOptics | HTTP 80 hoặc VISCA | Model, phiên bản SOC/ARM, serial |
| OBSBOT | Tail 2 REST hoặc VISCA | Tên, MAC, đầu ra, ghi hình |
| BirdDog | REST · HTTP 8080 | Firmware, serial |
| AIDA, Telycam | VISCA | Mã hex và giá trị quy đổi (dấu ≈) |

Bảng đầy đủ: [F01 · Đọc thử theo giao thức](./F01-kiem-thu-camera.md#f016--đọc-thử-theo-giao-thức).

## D. Điều khiển qua panel

**Quy trình chung cho mọi hãng:**

1. Gán camera vào CAM. Ghi thông số ban đầu.
2. Mở panel (**Camera**, **Motion**, **Presets**, **Record Center**). Chọn **Đường điều khiển**.
3. Đường trực tiếp: bấm **Đọc card mạng**, chọn card. Đường cần tài khoản (P2, Sony SDK, Telycam tracking): nhập tài khoản, có thể **Lưu mật khẩu Windows**.
4. Tích **Đã đối chiếu…** sau khi nhìn đúng máy.
5. Bấm **Đọc trạng thái**, thử từng lệnh, nhìn kết quả trên máy, khôi phục.
6. Thử **Theo dõi trạng thái**, rút mạng rồi cắm lại. Đúng: chỉ đọc lại, không phát lại lệnh ghi, phải tích đối chiếu lại.

**Theo hãng:**

| Hãng · đường | Lệnh cần thử | Kiểm tra trên máy |
|---|---|---|
| Canon XC | AF bật/tắt, vị trí nét, zoom %, WB tự động, iris/gain/shutter/ND, pan/tilt bước 100, preset 1–8, REC | Giá trị đọc lại, tốc độ gọi preset |
| Panasonic AW | AF, auto iris, nét %, iris %, zoom %, gain dB, shutter, WB AWB A/B/3200/5600/VAR, preset 1–8 | Vị trí đọc lại sau khi ống kính dừng |
| Panasonic CX (P2) | AF, auto iris, shutter, auto gain, ghi hình | File ghi sau Start/Stop |
| Blackmagic REST | WB, tint, iris %, nét %, AF một lần, WB tự động, REC | Giá trị đọc lại, làm tròn của ống kính |
| Canon EOS R, Z CAM | Bước ISO, WB, Av/Tv hoặc iris trước/tiếp | Thử ở đầu và cuối danh sách |
| LUMIX | Bắt đầu/dừng ghi | File ghi |
| OBSBOT Tail 2 | AF, Only Me, theo dõi người, focus, zoom, stream NDI/RTSP/SRT, preset 1–3 | Hành vi trên máy |
| Telycam | Tracking HTTP (9 trường), mục tiêu trái/phải, lưu vị trí 251/253/255 | Đọc lại trước và sau |
| Middle Control TCP | WB, iris, focus, gain, shutter, ND, bước pan/tilt/zoom 150 ms, preset | Cần ứng dụng gốc đang chạy, cùng số CAM |

## E. Sony SDK và Savonar

**Chuẩn bị.** Middle Control 4.2.0 gốc đã cài nhưng đang tắt. Máy Sony bật điều khiển từ xa qua mạng (Remote Shooting / Access Authentication). Nếu máy dùng SSH, chuẩn bị tài khoản và mật khẩu đặt trên máy.

1. Gán máy Sony vào CAM với loại **Sony Alpha / FX…**. Đọc trạng thái (bước C) để có MAC và model.
2. Panel **Camera** → **Sony SDK** → **Đọc card mạng** → chọn card. Nhập tài khoản SSH nếu có.
3. Tích **Giữ phiên Sony sau lệnh**. Tích **Đã đối chiếu**.
4. Gửi lệnh đầu tiên (ví dụ **AF Bật**). Lần đầu có thể chờ tới 46 giây. Trên thân máy có thể hiện yêu cầu ghép cặp: chấp nhận.
   - Đúng: "Đã gửi lệnh". Gửi lệnh thứ hai không phải chờ lại.
   - Lỗi: ghi nguyên văn ("Sony từ chối kết nối…", "hết thời gian chờ…").
5. Thử các lệnh cũ: AF, Auto iris/gain/shutter/WB, khẩu × 10, ISO (không có trên FX6).
6. **Savonar (phần mới, đoán theo app gốc, cần ghi kỹ):**

   | Thao tác | Nút | Ghi lại |
   |---|---|---|
   | Jog zoom | Motion → tốc độ jog → **Zoom Savonar −/+** rồi **Dừng** | Hướng, tốc độ, có dừng không |
   | Jog focus | **Focus Savonar −/+** rồi **Dừng** | Như trên |
   | Menu | Camera → **▲ ▼ ◀ ▶ OK MENU** | Menu trên máy có phản ứng không |
   | Nút gán | Chọn 1–9 → **Nhấn nút gán** | Chức năng gán trên máy có chạy không |
   | Shutter | **Chậm hơn**, **Nhanh hơn**, **Tốc độ**, **Góc**, ECS (Hz × 1000) | Giá trị shutter trên máy |
   | Lấy nét | Vùng lấy nét (Wide…Tracking spot), chế độ chạm, **Chạm lấy nét** X/Y ‰, **Hủy chạm** | Khung nét trên màn hình máy |
   | Tally | Tắt, Đỏ, Xanh, Vàng | Đèn tally |
   | FR7 / BRC-AM7 | Gọi preset, **Reset PTZ**, **Ngủ/Đánh thức** (FR7) | Chuyển động, trạng thái |

   Với mỗi nút: nếu không có phản ứng, ghi "Đã gửi nhưng máy không đổi". Nếu báo lỗi, ghi nguyên văn. Thông tin này dùng để sửa tên trường lệnh.

7. **Live RTP:** nhập cổng chuyển tiếp (mặc định 5004), bấm **Mở live RTP**. Ứng dụng báo cổng nhận. Mở VLC hoặc ffplay nghe `udp://127.0.0.1:5004` hoặc dùng file SDP. Ghi: có hình không, độ trễ, codec. Bấm **Dừng live RTP**.
8. Bỏ tích **Giữ phiên Sony**, đổi CAM hoặc card. Đúng: phiên đóng, lệnh không gửi nhầm máy.

## F. ATEM Link và đồng bộ hai chiều

**Chuẩn bị.** Node.js trên PATH. Biết IP của switcher và số input mà camera cắm vào. Có panel ATEM (phần cứng hoặc ATEM Software Control) để xoay núm camera control.

### F1. ATEM Link cho Blackmagic (một lệnh)

1. Gán camera Blackmagic. Mở **ATEM Link · CAM n**, đường **ATEM · UDP 9910**.
2. Chọn card, nhập **IPv4 ATEM** và **Input vật lý**, tích đối chiếu.
3. **Đọc trạng thái**: đúng là thấy PGM, PVW, WB, tint, iris.
4. Gửi WB kèm tint, iris %, focus %, zoom %. Nhìn camera. Ghi giá trị camera nhận.

### F2. Đồng bộ hai chiều liên tục (mọi loại camera)

1. Trong **ATEM Link**, chọn đường **ATEM ↔ camera · hai chiều liên tục**. Chọn card, nhập IP ATEM và input.
2. Chọn **Đường điều khiển camera**: `bmd`, `aw`, `xc`, `52381`, `1259`, `companion`, `external`. Bảng chỉ hiện các trường đường đó hỗ trợ.
3. Tích **Đã đối chiếu ATEM, input và camera**, bấm **Bật đồng bộ hai chiều liên tục**.
   - Đúng: bảng "Đồng bộ · CAM n ↔ input m" hiện giá trị đọc được từ ATEM.
4. **ATEM → camera:** xoay núm iris, focus, zoom hoặc đổi WB trên panel ATEM cho đúng input.
   - Đúng: nhật ký ghi "ATEM → camera · …", camera đổi theo. Xoay nhanh không làm camera chạy lại các giá trị cũ.
5. **Camera → ATEM:** nhập giá trị ở cột **Gửi từ camera**, bấm **Gửi**.
   - Đúng: camera đổi, nhật ký ghi "Camera → ATEM", panel ATEM hiển thị giá trị mới.
   - Bỏ tích **Phản hồi zoom về ATEM** rồi gửi zoom: camera đổi, ATEM không đổi.
6. Kiểm tra không có vòng lặp: sau mỗi thao tác, nhật ký ngừng ghi trong vài giây.
7. Rút mạng switcher. Đúng: báo **Mất liên kết ATEM**. Cắm lại, bật lại.
8. Đổi CAM hoặc gán camera khác. Đúng: phiên dừng.

Ghi vào bảng [F01 · ATEM hai chiều](./F01-kiem-thu-camera.md#atem-hai-chiều-liên-tục): model và firmware switcher, input, đường camera, hai chiều đạt hay không.

## G. Automations trên camera IP

**Chuẩn bị.** CAM đã gán camera IP. Mở **Automations · CAM n**.

### G1. Chuỗi preset

1. Lưu sẵn preset 1, 2 trên camera (bước D).
2. **Loại cue → Preset Sequence**, **Thứ tự preset** `1,2,1`, **Giữ (s)** 3, **Lưu cue**.
3. Panel IP hiện dưới cue: chọn đường, card, tích đối chiếu. Bấm **Chạy chuỗi preset IP**.
4. Đúng: camera đi 1 → 2 → 1, nghỉ giữa các bước. **Hủy các bước tiếp** ngăn bước kế.

### G2. Zoom Loop

1. **Loại cue → Zoom Loop**, **Vòng (s)** 5, **Nghỉ (s)** 1, có thể tích **Thu nhỏ trước**. **Lưu cue**.
2. Chọn đường: VISCA, AW, XC, Blackmagic, Tail 2, Sony SDK hoặc Middle Control TCP. Chọn card, tích đối chiếu.
3. **Chạy Zoom Loop IP**. Đúng: zoom tele ↔ wide liên tục, có nghỉ giữa vòng.
4. **Dừng Zoom Loop IP**. Đúng: vòng kết thúc. Với Sony SDK, zoom dừng hẳn sau khi bấm.
5. Ghi: thời gian thực tế một vòng, vị trí khi dừng. Thử bấm sang cửa sổ khác giữa chừng (mất tiêu điểm): vòng phải dừng.

### G3. Camera Shake

1. **Loại cue → Camera Shake**, **Biên độ** 10, tích **Pan** (và Tilt nếu muốn), **Tốc độ cue** 30. **Lưu cue**.
2. Chọn đường VISCA, AW, XC hoặc Middle Control TCP (cho APC-R qua ứng dụng gốc).
3. **Chạy Camera Shake IP**. Đúng: camera lắc qua lại quanh vị trí ban đầu, đổi chiều theo nhịp hiển thị.
4. **Dừng Camera Shake IP**. Đúng: camera dừng (VISCA và TCP gửi lệnh Stop).
5. Ghi: biên độ thực tế, nhịp, camera có trôi khỏi vị trí ban đầu sau nhiều nhịp không.

Bảng đường hỗ trợ: [F01 · Zoom Loop và Camera Shake](./F01-kiem-thu-camera.md#zoom-loop-và-camera-shake-trên-camera-ip).

## H. APC-R

**Chuẩn bị.** APC-R và gimbal đã kết nối CAN. Đóng Middle Control gốc. Dọn trống vùng quay.

### H1. Thêm và đọc trạng thái

1. **Controllers → APC-R devices → Add APC-R by IP…**, nhập IP, **Add**, gán cùng CAM với camera.
2. Mở APC-R, chọn card, bấm **Đọc trạng thái APC-R**. Ghi serial, firmware, LAN, BLE, CAN.
3. Rút dây CAN (giữ LAN), đọc lại. Đúng: gimbal **Chưa xác minh**, không báo đã kết nối.

### H2. Telemetry V2

1. **Motion** → **APC-R · Motion và telemetry V2** → chọn card → **Theo dõi telemetry V2**.
2. Đúng: số thứ tự tăng, pan/tilt/roll khớp gimbal (0,1° mỗi đơn vị).
3. Rút CAN: góc ẩn, nút điều khiển khóa. Rút LAN: sau 1,5 giây báo lỗi và tắt theo dõi.
4. Ghi: firmware, nhịp gói, đơn vị góc có đúng không.

### H3. Điều khiển V2

1. Khi telemetry chạy, tích **Đã đối chiếu APC-R và vùng chuyển động**. Tốc độ 8–20%.
2. Giữ ngắn **Pan −/+**, **Tilt −/+**, **Roll −/+**, **Zoom −/+**. Nhả ra phải dừng.
3. Thử **Dừng APC-R**, phím Esc, bấm sang cửa sổ khác giữa lúc quay. Đúng: dừng ngay.
4. Ghi: chiều thực tế của từng trục, thời gian từ lúc nhả đến lúc dừng.
5. Thử sáu lệnh REST (bấm hai lần để xác nhận): **Về giữa**, **Đổi ActiveTrack**, **Ngủ**, **Đánh thức**, **Quét lại BLE**, **Hiệu chỉnh gimbal** (chỉ khi đã chuẩn bị theo hướng dẫn hãng).

### H4. Firmware

1. Bấm **Đối chiếu firmware APC-R**. Đúng: hiện phiên bản thiết bị và firmware tham chiếu (mặc định 2.0.5), kèm **Có firmware mới hơn**, **Đang dùng bản mới nhất** hoặc **Chưa đủ chi tiết**.
2. Nếu Middle Things cung cấp URL chỉ mục HTTPS, nhập vào **Chỉ mục firmware** → **Cập nhật chỉ mục**. Ghi URL và kết quả.
3. Nạp firmware: bấm **Nạp firmware bằng Middle Updater** → xác nhận. Ứng dụng dừng V2 và mở Updater. Làm tiếp đúng quy trình và điền biên bản [F06](./F06-Middle-Updater.md).
4. Sau khi APC-R khởi động lại: đọc lại firmware (H1), chạy lại H2 và H3 trên cùng CAM.

## I. Live View và Multi View

1. Mở **Live View**, chọn CAM đã gán camera IP. Mở **Nguồn và OSD**.
2. Nhập URL cùng IP với camera:
   - JPEG/MJPEG: `http://<ip-camera>/...` (tích MJPEG nếu là luồng liên tục). Camera phải cho phép CORS.
   - RTSP: `rtsp://<ip-camera>/...` (cần FFmpeg).
3. Đúng: có hình. Thử URL khác IP: phải bị từ chối.
4. Rút mạng camera: hình mất nhưng điều khiển không bị ảnh hưởng. Cắm lại.
5. **Multi View** 4 hoặc 9 ô: thử nhiều camera cùng lúc.

## J. Mất mạng, kết nối lại, đổi CAM

Làm kèm ở mỗi bước B đến H:

1. Rút mạng trong lúc đang theo dõi trạng thái. Đúng: báo ngoại tuyến hoặc lỗi.
2. Cắm lại. Đúng: không có lệnh cũ nào tự chạy, phải tích đối chiếu lại mới gửi được.
3. Đổi CAM trong lúc đang chờ phản hồi. Đúng: phản hồi muộn không làm thay đổi CAM mới.
4. Thay một camera khác cùng IP (nếu có hai máy). Đúng: lệnh ghi bị chặn khi serial ONVIF khác bản ghi.

## Gửi lại kết quả

1. Điền bảng kết quả ở đầu [F01](./F01-kiem-thu-camera.md#bảng-kết-quả) và các bảng con (Savonar, ATEM, F06).
2. Gửi lại cho người phát triển:
   - Model, firmware, đường điều khiển và kết quả từng bước.
   - Thông báo lỗi nguyên văn và ảnh màn hình (đã che mật khẩu).
   - Với Savonar: nút nào máy không phản ứng.
   - Với APC-R V2: firmware, chiều trục, thời gian dừng.
   - Với ATEM: model switcher, chiều nào đạt.
3. Chỉ đánh dấu mục trong [kế hoạch](../Ke-hoach-Controllers-Camera-IP.md) là hoàn thành khi có bằng chứng trên đúng model và firmware.
