# Kế hoạch triển khai Controllers và thêm camera bằng IP

**Ngày lập** 14/12/2026 · **Phạm vi** Desktop Windows, React + Rust/Tauri · **Trạng thái** Mốc 1 hoàn thành · F02.1 đã lưu, gán và đọc trạng thái APC-R · Mốc 2 đã có driver VISCA thử nghiệm, chờ kiểm thử thiết bị · Mốc 3 đối chiếu serial ONVIF · Mốc 4 có đường điều khiển thử nghiệm cho 13 nhóm camera và Generic VISCA, Sony Savonar, ATEM hai chiều, Zoom Loop/Shake IP và tham chiếu firmware APC-R, chờ nghiệm thu theo model và firmware

Tài liệu này chi tiết hóa [F01 và F02 trong kế hoạch tổng](./Ke-hoach-trien-khai-Middle-Control-Windows.md#L295) theo ba ảnh giao diện Middle Control 4.2.0 do người dùng cung cấp.

**Mốc bàn giao đầu tiên** là thêm camera bằng IPv4, chọn loại camera, lưu thiết bị và gán CAM. Người dùng có thể kiểm tra mốc này khi chưa có camera thật. Mốc tiếp theo cần chứng minh ứng dụng điều khiển và đọc lại trạng thái trên một camera VISCA thật.

## 1. Điểm xuất phát trước mốc 1

| Thành phần | Hiện trạng cần tính đến |
|---|---|
| [Sidebar](./desktop/src/main.jsx#L49) | Controllers có Joystick mapping và các panel Pro. Chưa có danh sách thiết bị và nút Add by IP. |
| [Camera và ATEM](./desktop/src/Lab.jsx#L51) | Quét chỉ hiển thị thiết bị mô phỏng có sẵn. Biểu mẫu ghép yêu cầu endpoint và mã SIM. |
| [Trạng thái Rust](./desktop/src-tauri/src/studio.rs#L97) | Khởi tạo 9 CAM với model Studio Sim và endpoint cố định. |
| [Ghép camera](./desktop/src-tauri/src/studio/lab.rs#L624) | Chỉ chấp nhận endpoint của CAM đang chọn và mã SIM. Giữ luồng này cho kiểm thử mô phỏng. |
| [VISCA UDP](./desktop/src-tauri/src/studio/visca.rs) | Trạm nhận lệnh từ panel. Cần bổ sung chiều ứng dụng gửi lệnh tới camera và xử lý phản hồi. |

## 2. Luồng thao tác cần đạt

1. Mở **Controllers → Cameras → Add by IP…**. Hộp thoại **Add camera by IP** gồm **IP address**, **Camera type**, **Add** và **Cancel**. Giữ các mục điều hướng hiện có để người dùng vẫn truy cập được panel, Camera và ATEM.
2. Nhập IPv4 và chọn loại camera. Khi IP sai, hiển thị lỗi cạnh ô nhập. Khi IP đã tồn tại, dẫn tới thiết bị hiện có và cho phép sửa loại camera. Cancel hoặc Esc đóng hộp thoại và giữ nguyên dữ liệu.
3. Bấm **Add** để lưu thiết bị và mở trang chi tiết. Hiển thị tên, IP, loại, trạng thái kết nối và CAM đã gán. Cho phép lưu thiết bị khi chưa có mạng.
4. Chọn CAM 1–9 trên trang chi tiết. Nếu CAM đã có camera, hiển thị thiết bị cũ và mới, yêu cầu xác nhận trước khi thay. Giữ nguyên liên kết gimbal và mapping theo CAM. Không tự ghi đè cấu hình CAM khi chỉ bấm Add.
5. Khi đã có trình điều khiển phù hợp, thử kết nối, yêu cầu xác thực nếu cần và đọc thông tin thiết bị. Chỉ bật các thao tác đã xác định là được hỗ trợ. Hiển thị rõ **Chưa hỗ trợ giao thức**, **Đang kết nối**, **Cần xác thực**, **Ngoại tuyến** hoặc **Đã kết nối**.
6. Với camera phát hiện trên LAN, hiển thị biểu tượng kính lúp và trạng thái **Found on the network — not added yet**. Nút **Add this camera** dùng chung bước kiểm tra trùng, lưu và gán CAM với luồng nhập tay.

## 3. Danh mục Camera type

Giữ thứ tự 13 lựa chọn nhìn thấy trong ảnh. Mã loại lưu trong cấu hình cần ổn định khi đổi nhãn hiển thị. Theo dõi riêng kết quả kiểm thử từng model và firmware trước khi công bố khả năng điều khiển.

| STT | Nhãn trong danh sách |
|---:|---|
| 1 | Canon (CR-N PTZ / Cinema EOS / XF) |
| 2 | Canon EOS R (CCAPI — R1/R5 II/R6/R50 V…) |
| 3 | Panasonic AW / CX (PTZ + camcorders) |
| 4 | Panasonic LUMIX (GH / S / BS1H / BGH1) |
| 5 | Blackmagic (Pyxis / URSA / Studio) |
| 6 | Sony Alpha / FX3 / FX30 / FX6 / FR7 / Z200 / Z300 |
| 7 | Sony FX9 / Z280 / Z190 (Legacy Control) |
| 8 | Z CAM (E2 family) |
| 9 | PTZOptics |
| 10 | OBSBOT |
| 11 | BirdDog |
| 12 | AIDA Imaging |
| 13 | Telycam |
| 14 | Generic VISCA over IP (thử nghiệm) |

Lựa chọn thứ 14 do dự án bổ sung để thử giao thức. Chưa xác nhận mục này có trong dropdown gốc. Người dùng chọn giao thức trực tiếp, ứng dụng không suy ra từ tên hãng.

## 4. Thứ tự triển khai

### Mốc 1 · P0 · Thêm, lưu và gán camera

- [x] **F01.1** Bổ sung hai nhóm APC-R devices và Cameras trong sidebar. Giữ đường dẫn đến Joystick mapping và các panel Pro. Chỉ bật Add APC-R by IP khi có luồng lưu APC-R.
- [x] **F01.2–3** Tạo hộp thoại và danh mục loại camera dùng chung giữa React và Rust. Kiểm tra IPv4 và loại hợp lệ ở Rust, hiển thị lỗi tại React. Chặn gửi hai lần khi đang lưu.
- [x] **F01.4** Lưu danh sách thiết bị độc lập với 9 vị trí CAM. Mỗi thiết bị có ID nội bộ, IPv4, mã loại, tên và danh tính phần cứng nếu đọc được. Lưu liên kết CAM riêng. Cho phép sửa IP, đổi loại, bỏ gán và xóa thiết bị.
- [x] Khôi phục danh sách sau khi khởi động. Đọc được cấu hình cũ chưa có danh sách thiết bị. Kiểm tra lại kết nối trước khi báo online. Không lưu mật khẩu dạng văn bản trong cấu hình hoặc log.
- [x] Khi thay camera, tăng phiên kết nối và bỏ phản hồi từ phiên cũ. Khóa lệnh mô phỏng đối với CAM đã gán thiết bị thật.

**Nghiệm thu** — Thêm `192.168.10.84` với loại Canon, gán CAM 3, mở lại ứng dụng và thấy đúng IP, loại và CAM. Nếu chưa có trình điều khiển Canon, giao diện ghi rõ giới hạn này. CAM khác vẫn giữ cấu hình ban đầu.

**Kết quả ngày 14/12/2026** · Windows x64, Middle Control 0.1.0 debug, Rust GNU, NSIS. [Ảnh sau khi mở lại với Pro tắt](./docs/camera-ip.png) cho thấy Canon tại `192.168.10.84` vẫn gắn với CAM 3. Mở **Controllers → Cameras → Add by IP…** để thêm thiết bị. Chọn IP đã lưu để sửa thông tin hoặc thay liên kết CAM. Khi bỏ gán, CAM trở về mô phỏng.

- 22/22 test Rust đạt, gồm đọc cấu hình cũ, lưu và đọc lại 13 loại, chặn dữ liệu sai hoặc trùng và bỏ phản hồi WB của phiên cũ.
- 57/57 test desktop đạt sau khi đóng gói xong, gồm kiểm tra 13 mã và nhãn sau khi khởi động lại, sửa IP trùng, hủy thay thế, gán CAM 3, sửa, bỏ gán và xóa thiết bị.
- Build React và bộ cài NSIS thành công. MinGW cảnh báo nhiều manifest khi liên kết file thực thi.
- Chưa có trình điều khiển camera IP trong mốc này. Ứng dụng không báo online cho camera chỉ mới lưu IP. Nút thêm APC-R vẫn khóa.

### Mốc 2 · P0 · Điều khiển một camera thật

**Chờ kiểm thử thiết bị** · Chưa xác minh model, firmware, cổng và card mạng. Test UDP của panel không xác nhận khả năng điều khiển camera thật.

- [x] **F01.5 · Driver thử nghiệm.** Chọn Generic VISCA over IP khi lưu camera. Trong chi tiết camera, chọn card cùng mạng con rồi bấm **Đọc VISCA**. Driver dùng socket UDP riêng, cổng đích 52381, thời hạn 1,5 giây mỗi yêu cầu, kiểm tra IP nguồn và số thứ tự, không tự gửi lại.
- [x] **F01.5 · Bù sáng ngược.** Đọc mã hãng, model, ROM và trạng thái bù sáng. Khi bấm đổi hoặc khôi phục, kiểm tra lại mã và giá trị cũ, chờ camera hoàn tất lệnh rồi đọc lại. Nếu có serial đã lưu, phải đọc khớp qua ONVIF trước khi ghi. Xem [quy trình thử](./docs/F01-kiem-thu-camera.md#kiểm-tra-điều-khiển).
- [ ] **F01.5** Ghi model, firmware, giao thức, cổng và card mạng đã xác minh trên camera thật.
- [ ] Thử mất mạng và kiểm tra đúng thiết bị khi kết nối lại trên LAN thật.
- [ ] Đọc một thông số được hỗ trợ, thay đổi trong giới hạn thiết bị, đọc lại từ camera và khôi phục giá trị ban đầu. Nếu thử PTZ, kiểm tra dừng khi nhả cần hoặc đổi CAM.

**Nghiệm thu** — Lưu bằng chứng giá trị trước, sau và sau khi khôi phục trên thiết bị thật. Rút mạng phải thấy trạng thái ngoại tuyến. Cắm lại không được tự phát lại lệnh điều khiển cũ. Nếu chưa có phần cứng, ghi rõ “Chờ kiểm thử thiết bị”.

### Mốc 3 · P1 · Phát hiện thiết bị và kết nối lại

- [x] **F01.7 · Chọn card mạng trên Windows.** Mở [Kiểm tra mạng IPv4](./docs/camera-ip-network.png) khi thêm hoặc sửa camera và APC-R. Chọn card theo tên, IPv4 và độ dài tiền tố. Bấm **Làm mới card mạng** sau khi đổi mạng. Ứng dụng nhớ lựa chọn trong phiên và vẫn cho lưu IP thủ công nếu không có card phù hợp.
- [x] Đối chiếu IP nhập với mạng con của card đã chọn. Cảnh báo khi trùng IP của card, nhập địa chỉ mạng, địa chỉ quảng bá hoặc khác mạng con. Kết quả chỉ dựa trên cấu hình Windows, chưa xác minh kết nối đến thiết bị.
- [x] **F01.7–8 · Tìm camera ONVIF qua WS-Discovery.** Mở **Controllers → Cameras → Add by IP… → Kiểm tra mạng IPv4**, chọn card và bấm **Tìm camera ONVIF**. Trong [danh sách kết quả mô phỏng](./docs/camera-onvif.png), bấm **Add this camera** để điền IP. Kiểm tra loại camera rồi bấm **Add** để lưu. Vẫn có thể nhập IP thủ công.
- [x] **F01.7–8 · Thiết bị chỉ khai báo `tds:Device`.** WS-Discovery gửi hai probe `dn:NetworkVideoTransmitter` và `tds:Device` theo [tài liệu ONVIF](https://www.onvif.org/wp-content/uploads/2026/01/ONVIF_Device_Feature_Discovery_Specification_25.06.pdf#page=51), nhận phản hồi khớp một trong hai mã truy vấn. Vẫn dùng IP nguồn và gộp theo UUID như trước.
- [ ] Xác minh phát hiện trên LAN với từng model và firmware thật, ghi kiểu thiết bị mà máy khai báo.
- [x] Khi sửa IP thủ công của camera hoặc APC-R đang gán CAM, [hiển thị CAM, IP cũ và IP mới](./docs/camera-ip-confirm.png). Hủy giữ nguyên dữ liệu đã lưu. Rust từ chối đổi IP nếu thiếu xác nhận, sai IP cũ hoặc phiên bản danh sách đã thay đổi.
- [x] **F01.7–8 · Đối chiếu UUID ONVIF khi tìm lại.** Khi chọn **Add this camera**, lưu UUID hợp lệ từ `EndpointReference` cùng IP nguồn. Nếu cùng UUID chuyển sang IP mới hoặc IP đã lưu trả về UUID khác, chọn **Đối chiếu camera** để [xem thông tin cũ và mới](./docs/camera-onvif-uuid.png). Chỉ cập nhật sau khi xác nhận. Giữ nguyên CAM, tăng phiên khi thay IP hoặc UUID. Có thể bổ sung UUID cho camera đã nhập tay tại cùng IP.
- [x] **F01.7–8 · Kiểm tra lại camera đã lưu.** Mở IP trong **Controllers → Cameras → Kiểm tra mạng IPv4**, chọn card rồi bấm [Kiểm tra lại ONVIF](./docs/camera-onvif-recheck.png). Chỉ hiển thị kết quả liên quan đến IP hoặc UUID đã lưu. Có thể bổ sung UUID hoặc xác nhận đổi IP từ đây. Khi IP cũ vẫn trả lời và UUID xuất hiện ở IP mới, ứng dụng báo xung đột và chặn cập nhật từ kết quả tìm kiếm. Nếu không có phản hồi phù hợp, giữ nguyên bản ghi và CAM.
- [x] **F01.7–8 · Đối chiếu serial thủ công.** Mở camera đã lưu, chọn **Ghi serial camera** và nhập serial từ nhãn máy. Khi đổi IP thủ công hoặc xác nhận cập nhật ONVIF, nhập lại serial tại thiết bị đích. [Nếu serial không khớp](./docs/camera-serial.png), ứng dụng chặn cập nhật. Chọn **Serial nhập tay** để sửa hoặc xóa giá trị đã lưu. Camera chưa ghi serial vẫn dùng luồng xác nhận IP và UUID hiện có.
- [x] **F01.7–8 · Đọc serial ONVIF theo yêu cầu.** Sau khi tìm hoặc kiểm tra lại camera, chọn **Đọc serial ONVIF** ở kết quả không xung đột. Ứng dụng hiển thị model, firmware và serial từ [GetDeviceInformation](https://www.onvif.org/specs/core/ONVIF-Core-Specification-v1906.pdf#page=61). Nếu serial khác bản ghi, giao diện khóa **Đối chiếu camera** cho kết quả đó. Nếu khớp, vẫn phải xác nhận thay đổi như trước. Ứng dụng không tự lưu serial hoặc chuyển CAM.
- [x] **F01.7–8 · Tự đối chiếu serial khi phát hiện.** Khi bấm **Tìm camera ONVIF** hoặc **Kiểm tra lại ONVIF**, ứng dụng tự đọc serial của kết quả khớp IP hoặc UUID với camera đã ghi serial, kể cả khi IP và UUID không đổi. Bỏ qua kết quả xung đột. Trong lúc đọc hoặc [khi serial khác bản ghi](./docs/camera-onvif-auto.png), nút **Đối chiếu camera** bị khóa. Nếu serial khớp, vẫn cần nhập serial trên nhãn và xác nhận thay đổi. Camera chưa ghi serial vẫn có thể đọc theo yêu cầu.
- [x] **F01.7–8 · Đối chiếu serial tại IP nhập tay.** Mở camera đã ghi serial, chọn card trong **Kiểm tra mạng IPv4**, nhập IP mới và bấm **Lưu**. Chọn **Đọc serial ONVIF** để kiểm tra trực tiếp IP mới mà không cần tìm camera. Trong hộp xác nhận, nút **Xác nhận đổi IP** bị khóa khi đang đọc hoặc [khi serial khác bản ghi](./docs/camera-manual-onvif.png). Nếu đã phát hiện sai serial, phải đọc lại khớp để mở khóa trong lần xác nhận này. Vẫn cần nhập đúng serial trên nhãn và xác nhận thủ công.
- [x] **F01.7–8 · Đọc serial trực tiếp tại IP đã lưu.** Mở camera đã lưu, chọn card trong **Kiểm tra mạng IPv4** rồi bấm **Đọc serial tại IP đã lưu**. Có thể đọc trước khi tìm hoặc khi **Kiểm tra lại ONVIF** không trả về kết quả liên quan. Ứng dụng hiển thị model, firmware và serial, so sánh với serial nhập tay nếu có. Thao tác này không sửa bản ghi, chuyển CAM hay xác nhận kết nối điều khiển.
- [x] **F01.7–8 · Đối chiếu serial trước khi gán CAM.** Khi đã chọn card mạng và camera có serial nhập tay, chọn **Gán CAM** để đọc lại serial tại IP đã lưu. Giao diện khóa **Thay camera** trong lúc đọc, khi đọc lỗi hoặc [khi serial không khớp](./docs/camera-bind-onvif.png). Đọc lại khớp rồi xác nhận để chuyển CAM. Nếu muốn gán ngoại tuyến, bấm **Hủy**, bỏ chọn card mạng và kiểm tra nhãn máy. Camera chưa ghi serial và APC-R giữ luồng gán cũ.
- [x] **F01.7–8 · Đổi card sau khi chọn kết quả ONVIF.** Sau **Add this camera**, nếu đổi, bỏ chọn hoặc làm mới card mạng, ứng dụng bỏ IP và UUID lấy từ kết quả cũ. IP do người dùng nhập tay vẫn được giữ.
- [x] **F01.7–8 · Xác nhận trước khi xóa UUID.** Khi đổi IP thủ công, [cảnh báo UUID sẽ bị xóa](./docs/camera-uuid-reset.png) kể cả khi chưa gán CAM và chưa ghi serial. Chọn **Hủy** để giữ bản ghi. Muốn tìm IP mới theo UUID, mở lại camera từ IP đã lưu rồi chọn **Kiểm tra lại ONVIF**. Rust từ chối thay đổi nếu thiếu hoặc sai xác nhận IP cũ.
- [x] **F01.7–8 · Đọc lại serial khi xác nhận cập nhật ONVIF.** Với camera đã ghi serial, bấm **Đối chiếu camera** để đọc lại serial tại IP đích qua card đã chọn. Nút **Xác nhận cập nhật** bị khóa khi đang đọc, khi đọc lỗi hoặc [khi serial đã thay đổi sau lần tìm kiếm](./docs/camera-update-serial.png). Bấm **Đọc serial ONVIF** để thử lại. Chỉ xác nhận được khi cả serial vừa đọc và serial nhập từ nhãn đều khớp bản ghi. Nếu không đọc được, có thể hủy và đổi IP thủ công sau khi kiểm tra nhãn.
- [ ] Kiểm chứng danh tính phần cứng trên LAN thật và khi kết nối lại. Nếu IP đổi hoặc trỏ sang thiết bị khác, yêu cầu xác nhận trước khi chuyển liên kết CAM. Không tự hợp nhất hai camera chỉ vì trùng model.

**Nghiệm thu** — Quét hai lần và thêm thủ công cùng một camera chỉ tạo một bản ghi. Camera chưa thêm không chiếm CAM. Khởi động lại vẫn giữ camera đã lưu dù thiết bị đang tắt.

### Mốc 4 · P1–P2 · Mở rộng theo model và tích hợp

- [x] **F01.6 · Đọc thông tin theo giao thức.** Trong Controllers → Cameras, mở IP đã lưu, chọn card mạng và bấm **Đọc trạng thái camera**. Đã thêm Canon XC và Panasonic AW CGI, CCAPI, LUMIX CGI, Blackmagic REST, Sony CGI cho hai nhóm Sony, Z CAM và BirdDog. [Bảng F01](./docs/F01-kiem-thu-camera.md) ghi đường thử, thông số và giới hạn từng nhóm.
- [x] **F01.6 · Đọc vị trí zoom qua VISCA.** Có thể giữ loại camera đã lưu và chọn thủ công UDP 1259 hoặc 52381 theo tài liệu của máy. Đây là truy vấn đầu tiên của driver VISCA. Muốn thử đổi bù sáng, dùng luồng Generic VISCA riêng ở mốc 2.
- [x] **F01.6 · PTZOptics và Panasonic AW.** Đọc mã model, phiên bản và serial nếu có qua HTTP trên Move 4K / Link 4K. Sau QID và QSV, đọc riêng zoom, focus và iris của AW, hiển thị chế độ iris và lỗi từng trường.
- [x] **F01.6 · Truy vấn VISCA theo thông số.** Chọn từng mục zoom, focus, iris, WB hoặc mã hãng/model/ROM trên UDP 1259 hoặc 52381, kể cả với Generic VISCA. Đổi mục sẽ xóa kết quả cũ. Không ghi thiết lập.
- [x] **F01.6 · Lấy nét Canon XC và Panasonic AW.** Hiển thị chế độ và vị trí nếu Canon trả về. Với Panasonic AW, đọc, chuyển tự động/thủ công, kiểm tra lại và khôi phục chế độ qua HTTP 80. Chặn ghi khi model, phiên bản hoặc chế độ đã đổi. Nếu đã ghi serial, yêu cầu ONVIF đọc khớp trước khi đổi.
- [x] **F01.6 · Tổng hợp VISCA và firmware ONVIF.** Chọn UDP 1259 hoặc 52381 theo thiết bị, gồm cả OBSBOT, AIDA và Telycam có VISCA tương thích. Đọc sáu thông số và tách ROM khỏi phiên bản ONVIF. Không tự chọn giao thức theo hãng.
- [x] **F01.6 · Panasonic CX.** Chọn P2 TCP 49152 trong nhóm AW / CX, đăng nhập từng lần để đọc model, serial và phiên bản giao thức. Giữ đường CGI riêng cho AW.
- [x] **F01.6 · OBSBOT.** Tail 2 có trình đọc REST cho tên, MAC, phiên bản, đầu ra, ghi hình và chế độ lấy nét. Cấu hình VISCA quy đổi vị trí focus, mức gain, iris và shutter.
- [x] **F01.6 · AIDA và Telycam.** Đọc theo cấu hình VISCA của hãng. Nhận diện chín chuỗi model AIDA, áp bảng mặc định. Kiểm tra mã hãng Telycam và áp bảng iris, gain, shutter riêng. Giữ mã gốc để đối chiếu.
- [x] **F01.6 · Sony SDK.** Đọc mô tả HTTP, đối chiếu lại MAC và model trước khi thử kết nối trực tiếp bằng thư viện cài sẵn của bản 4.2.0. Hỗ trợ truyền tài khoản SSH cho phiên thử và đóng phiên sau khi đọc. Giữ Sony Legacy trên CGI.
- [x] **F01.6 · Camera, Motion, Presets và Record Center.** Chọn giao thức theo nhóm thiết bị và chức năng. Gửi trực tiếp qua card đã chọn hoặc qua API Middle Control theo CAM. Khóa lại khi đổi đích. Xác nhận trước khi lưu preset.
- [x] **CX và OBSBOT.** Thêm các công tắc AF, auto iris, shutter và ghi hình P2. Tail 2 có focus, zoom, Only Me, stream, preset và ghi hình qua HTTP.
- [x] **AIDA, OBSBOT và Telycam.** VISCA 52381 và 1259 hỗ trợ ghi mã phơi sáng, WB, lấy nét, zoom, bước pan/tilt và preset. Telycam có chín trường tracking qua web.fcgi với kiểm tra sau ghi.
- [x] **Sony SDK.** Phiên ngắn theo lệnh, đối chiếu MAC và model, đợi thông số trước khi cho phép gửi. Hỗ trợ chế độ tự động, khẩu, về giữa FR7/BRC-AM7 và ghi FX6.
- [x] **AIDA** · Đọc bảng iris, gain và shutter từ HTTP 80 khi chọn cấu hình VISCA. Chọn bảng shutter theo frame rate. Giữ mã gốc, phân biệt giá trị theo máy và ước tính.
- [x] **Telycam** · Chọn VISCA ở panel Camera để chuyển mục tiêu trái/phải và xác nhận trước khi ghi vị trí 251, 253, 255 hoặc 254. Vị trí 254 còn thử nghiệm.
- [x] **Sony SDK** · Có thể giữ một phiên theo panel sau lệnh đầu. Kiểm tra lại IP, CAM, card, MAC và model trước khi gửi. Đóng khi bỏ chọn hoặc đổi đích.
- [x] **Canon XC và Panasonic AW** · Thêm [điều khiển trực tiếp trên HTTP 80](./docs/F01-kiem-thu-camera.md#canon-xc-và-panasonic-aw-trực-tiếp) cho Camera và Motion. AW có thêm Presets. Đọc lại chế độ hoặc vị trí sau khi ghi, kiểm tra serial ONVIF nếu đã lưu.
- [x] **API Middle Control** · Cho phép chọn TCP 11580 hoặc 11584 cho cả 13 nhóm camera và Generic VISCA. Gửi theo CAM đã gán trong Camera, Motion, Presets và Record Center. Khả năng thực hiện từng lệnh phụ thuộc ứng dụng gốc và thiết bị kết nối.
- [x] **F01.6 · Điều khiển trực tiếp.** Mở rộng Canon XC, Panasonic AW/P2, Sony, AIDA, Telycam và OBSBOT. Thêm lệnh cho CCAPI, Z CAM E2, LUMIX, BirdDog và Blackmagic REST. Cho phép chọn VISCA 1259 hoặc 52381 với thiết bị hỗ trợ. Xem [phạm vi từng driver](./docs/F01-kiem-thu-camera.md#mở-rộng-driver-ip-và-tích-hợp).
- [x] **Kết nối.** Cho phép lưu mật khẩu trong Windows Credential Manager với P2, Sony SDK và Telycam. Tùy chọn đọc lại trạng thái khi mất kết nối trên các đường hỗ trợ, không tự gửi lại lệnh ghi.
- [x] **Tích hợp.** Thêm bước chuyển động bằng tay cầm, chuỗi preset IP, ghi hình theo driver và ATEM Link cho Blackmagic. Live/Multi View nhận nguồn HTTP(S) hoặc RTSP cùng IP với camera đã gán.
- [x] **Sony Savonar.** Theo SonySavonarDriver và MiddleSonyShim bản 4.2.0: jog zoom và focus có lệnh dừng, phím menu, nút gán 1–9, chạm lấy nét, vùng lấy nét, bước và loại shutter, ECS, tally, preset và reset FR7/BRC-AM7, ngủ và đánh thức FR7. Live RTP qua cổng UDP riêng, chỉ nhận gói từ IP camera và chuyển tới 127.0.0.1. Xem [cách thử](./docs/F01-kiem-thu-camera.md#sony-savonar-qua-sony-sdk).
- [x] **ATEM hai chiều liên tục.** Chọn **ATEM ↔ camera** trong ATEM Link cho mọi loại camera. Giữ phiên UDP 9910, chuyển thay đổi từ panel ATEM tới camera theo đường đã chọn, ghi lại giá trị camera chấp nhận về ATEM, có tùy chọn phản hồi zoom và focus như AtemZoomFeedback/AtemFocusFeedback. Lọc giá trị vọng lại trong 1,5 giây, chỉ gửi giá trị mới nhất. Xem [cách thử](./docs/F01-kiem-thu-camera.md#atem-hai-chiều-liên-tục).
- [x] **Zoom Loop và Camera Shake trên camera IP.** Cue đã lưu chạy trên VISCA, AW, XC, Blackmagic, Tail 2, Sony SDK và Middle Control TCP theo khả năng từng đường. Stop đợi lệnh đang chờ rồi gửi lệnh dừng. Xem [bảng đường hỗ trợ](./docs/F01-kiem-thu-camera.md#zoom-loop-và-camera-shake-trên-camera-ip).
- [ ] Cấu hình theo firmware đã xác minh và kiểm thử ba mục trên với thiết bị thật: tên trường lệnh Savonar, định dạng RTP, phản hồi ATEM theo model switcher, thời gian vòng và vị trí dừng.
- [ ] Đối chiếu danh sách lệnh theo từng model và kiểm tra tương thích với ứng dụng gốc trên thiết bị thật.
- [ ] **F01.6 · Kiểm thử máy thật.** Ưu tiên Canon CR-N và Panasonic AW. Xác minh riêng từng model, phiên bản phần mềm, quyền truy cập và cổng.
- [x] Lập [bảng kiểm thử theo model và firmware](./docs/F01-kiem-thu-camera.md) cho 13 nhóm camera, có biên bản F01.5 và tách riêng hai đường điều khiển Blackmagic qua IP trực tiếp và input ATEM.
- [ ] Điền model, firmware và kết quả thực tế cho kết nối, đọc trạng thái, iris, WB, PTZ, preset, ghi hình và video kèm bằng chứng.
- [ ] Kiểm tra Camera, Motion, Presets, Joystick, ATEM Link, Automations, Record Center và Live/Multi View theo khả năng từng thiết bị. Kiểm tra luồng video riêng với kết nối điều khiển.

**Nghiệm thu** — Mỗi tính năng được bật có kết quả thử đúng model. Khi đổi CAM trong lúc chờ lệnh, phản hồi cũ không làm thay đổi camera mới.

### Nhánh F02.1 · APC-R qua IP

- [x] Bổ sung **Controllers → APC-R devices → Add APC-R by IP…**. Dùng chung kiểm tra IP và lưu thiết bị, giữ loại APC-R riêng với danh mục camera.
- [x] Cho phép gán một APC-R và một camera vào cùng CAM, bỏ gán độc lập và khôi phục khi mở lại. Giữ luồng thiết lập USB thuộc F02.
- [x] **F02.1 · Đọc APC-R theo IP.** Truy vấn riêng IP đã lưu bằng okAPCR qua UDP và đọc REST status/state. Đối chiếu serial nếu cả hai đường có dữ liệu. Chỉ xác nhận trạng thái liên kết gimbal khi có cờ CAN. Không đổi CAM theo giá trị thiết bị trả về.
- [x] **F02.1 · Motion và Presets qua API Middle Control.** Đọc định kỳ pan, tilt, roll và zoom theo CAM, kiểm tra danh sách APC-R kết nối. Hỗ trợ bước 150 ms kèm Stop, đặt vị trí, về giữa, ActiveTrack và preset chung của CAM.
- [x] **F02.1 · Motion** · Chọn APC-R trực tiếp để theo dõi LAN và CAN qua UDP 2390 và REST. Chỉ đọc, dừng theo dõi khi lỗi hoặc đổi đích.
- [x] **F02.1 · Telemetry V2 trực tiếp.** Trong Motion, chọn **APC-R · Motion và telemetry V2**, chọn card rồi bật **Theo dõi telemetry V2**. Đăng ký unicast UDP 2390 từ 11582, yêu cầu 30 Hz và gia hạn khoảng mỗi giây. Đọc góc, trạng thái CAN, BLE và các trường tùy chọn. Trước khi xác nhận điều khiển, panel chỉ theo dõi.
- [x] **F02.1 · Chuyển động trực tiếp.** Giữ nút pan, tilt, roll hoặc zoom để gửi vận tốc bằng UDP V2. Nhả nút cuối, bấm Dừng, nhấn Esc, mất tiêu điểm, mất CAN hoặc hết hạn dữ liệu sẽ gửi vận tốc 0. Khi đóng phiên, gửi nốt các gói dừng về IP cũ.
- [x] **F02.1 · Lệnh riêng của APC-R V2.** Về giữa, đổi ActiveTrack, hiệu chỉnh, ngủ, đánh thức và quét lại BLE qua HTTP 80 theo ứng dụng gốc. Xác nhận trước khi gửi. Không cần mở Middle Control gốc.
- [x] **Firmware APC-R.** Cho phép đối chiếu phiên bản qua UDP và REST trước khi bật V2. Hiển thị khác biệt khi hai nguồn trả về phiên bản khác nhau.
- [x] **Firmware APC-R · tham chiếu và nạp.** Theo ApcrFirmwareReference: phiên bản mặc định 2.0.5, tải chỉ mục JSON HTTPS từ giao diện, lưu đệm kèm thời điểm, báo có bản mới hơn. Nút **Nạp firmware bằng Middle Updater** dừng mọi phiên V2 rồi mở Updater đã cài theo [F06](./docs/F06-Middle-Updater.md). Xem [cách thử](./docs/F01-kiem-thu-camera.md#firmware-apc-r-và-middle-updater).
- [ ] Nạp firmware thật bằng Middle Updater, đọc lại phiên bản và kiểm tra điều khiển sau khởi động lại trên đúng serial. Xác nhận URL chỉ mục chính hãng.
- [ ] [Thử chuyển động và dừng trên thiết bị thật](./docs/F01-kiem-thu-camera.md#điều-khiển-apc-r-v2-trực-tiếp). Đối chiếu chiều và tốc độ từng trục, thời gian dừng thực tế, mức zoom và sáu lệnh HTTP trên từng firmware.
- [ ] Đối chiếu [định dạng V2 và quy trình thử](./docs/F01-kiem-thu-camera.md#apc-r-telemetry-v2-trực-tiếp) với gói thật. Ghi firmware, nhịp phản hồi, đơn vị góc và trường tùy chọn theo model.
- [ ] Đọc trạng thái LAN và gimbal từ APC-R thật. Kiểm tra ngắt gimbal khi LAN vẫn kết nối.

**Kết quả ngày 14/12/2026** · Windows x64, Middle Control 0.1.0 debug, Rust GNU. [Ảnh sau khi mở lại với Pro tắt](./docs/apcr-ip.png) cho thấy APC-R `192.168.10.85` trên CAM 3. Test xác nhận camera Canon `192.168.10.84` vẫn gán CAM 3 sau khi bỏ gán APC-R. Hai nhóm dùng chung kiểm tra IP trùng.

Khi gán APC-R qua IP, ứng dụng dừng chuyển động gimbal mô phỏng và hiển thị riêng LAN và gimbal là **Chưa xác minh**. Bỏ gán sẽ khôi phục APC-R và gimbal mô phỏng. Từ 15/12, mở chi tiết và chọn card để đọc trạng thái theo yêu cầu. Từ 16/12 có thể bật theo dõi LAN và CAN trong Motion. Không tự bật khi khởi động.

**Nghiệm thu** — Ngắt gimbal khi APC-R vẫn online phải khóa điều khiển chuyển động và giữ kết nối camera. Bỏ gán APC-R không xóa camera cùng CAM.

## 5. Kiểm thử và bàn giao

### Bộ cài phát hành, ghi log và chẩn đoán lỗi · 17/12/2026

- [x] Giai đoạn 1–6 (commit `de7d1e6` → `f39ded5`): log xoay vòng và file crash tại `%LOCALAPPDATA%\studio.recmedia.middlecontrol\logs`, che mật khẩu/token; log lỗi giao diện và ErrorBoundary; mục Hỗ trợ xuất gói chẩn đoán .zip; bộ cài kèm Node.js và tự kiểm tra thành phần; NSIS cài cho cả máy, bootstrapper WebView2, rule firewall Private/Domain; ký số qua `scripts/sign.mjs`; `--symbolize` giải mã crash bằng PDB; workflow `release-windows.yml`.
- [x] Windows x64 · Rust 120/120, unit Node 8/8, desktop 82/82. Cargo fmt đạt. Clippy giữ ba cảnh báo cũ.
- [x] Cài thử trên máy dev (Windows 11 Pro 26H2, en-US) bằng [install-check.ps1](./desktop/tests/install-check.ps1): bộ cài release build `f39ded5`, ký bằng chứng chỉ thử nghiệm, SHA-256 `b41147437c586e6d5a396cac4d591b89e49462cfacbb2ec2d1f8904935d61a1b`. Đạt toàn bộ 28 mục: cài im lặng 5 s, mục gỡ trong HKLM, exe và uninstall.exe có chữ ký, shortcut Start menu, một rule firewall trỏ đúng exe kể cả khi cài đè, app mở không crash, Node.js chạy từ `runtime\node` của bộ cài; gỡ xóa exe, runtime và rule firewall, giữ log. Sau khi gỡ còn khóa `HKLM\Software\RecMedia\Middle Control` lưu thư mục cài (mặc định của Tauri, xóa khi chọn xóa dữ liệu).
- [x] Crash bản release không có PDB giải mã được bằng `middle-control.exe --symbolize` ra hàm và file:dòng.
- [ ] Chờ chứng chỉ code signing thật (secret `WINDOWS_PFX_BASE64`, `WINDOWS_PFX_PASSWORD`) và kiểm SmartScreen.
- [ ] Chờ chọn gói FFmpeg LGPL (`vars.FFMPEG_ZIP_URL`, `vars.FFMPEG_ZIP_SHA256`). Bản LGPL không có DeckLink/SDI.
- [ ] Chờ chạy workflow `release-windows.yml` lần đầu trên GitHub (chưa push).
- [ ] Chờ cài thử trên máy sạch hoặc Windows Sandbox (đã bật, cần khởi động lại máy dev): máy không có Node.js và WebView2, giao diện bộ cài tiếng Việt trên Windows tiếng Việt, mạng camera Public/Private.

### F01.7–8 · Tìm thiết bị ONVIF chỉ khai báo tds:Device · 17/12/2026

- [x] Rust 105/105, gồm bài nhận phản hồi `tds:Device` cho probe thứ hai, từ chối mã truy vấn lạ và kiểu `Device` sai namespace. Bài UDP loopback cũ vẫn đạt.
- [ ] Các mục còn lại của kế hoạch đều cần thiết bị thật (camera, switcher ATEM, APC-R). Không còn hạng mục phần mềm mở.
- [x] Lập [hướng dẫn kiểm thử thiết bị thật từng bước](./docs/Huong-dan-test-thiet-bi-that.md) theo thứ tự A–J, từ thêm camera đến APC-R và Middle Updater.

### Sony Savonar, ATEM hai chiều, Zoom Loop/Shake IP và firmware APC-R · 17/12/2026

- [x] Đối chiếu SonySavonarDriver, SavonarRtpRelay, ApcrFirmwareReference, ApcrFirmwareIndex trong MiddleControl.Core/App 4.2.0 và bảng lệnh của MiddleSonyShim.dll đã cài. Chuỗi trong DLL managed bị mã hóa nên tên trường lệnh Savonar và URL chỉ mục firmware chưa xác nhận. Phiên bản tham chiếu 2.0.5 lấy từ bộ nhớ đệm của bản gốc trên máy phân tích.
- [x] Windows x64 debug · Rust 104/104, unit Node 5/5, desktop 81/81, không bỏ qua test nào. Cargo fmt đạt. Clippy giữ ba cảnh báo cũ. Đã thêm bài loopback cho relay RTP, phiên ATEM liên tục qua UDP 9910, lọc vọng lệnh, bảng lệnh Savonar, tham chiếu firmware và bài WebView2 chạy Zoom Loop, Camera Shake, đồng bộ hai chiều trên CAM gán camera VISCA với IPC giả lập.
- [x] CAM đã gán camera IP lưu được cue Zoom Loop và Camera Shake. Bộ chạy cue mô phỏng vẫn khóa cho CAM này.
- [x] Đóng gói NSIS debug. SHA-256 của bộ cài `Middle Control_0.1.0_x64-setup.exe` là `D52969504E0B003F6EFB9F23FCDFD3DF218EE6663A93D8E684436EB22E1716C8`.
- [ ] Chờ thử trên thiết bị thật theo [biên bản F01](./docs/F01-kiem-thu-camera.md#sony-savonar-qua-sony-sdk): thân máy Sony có SDK, switcher ATEM có panel, camera VISCA/AW/XC cho cue IP và APC-R với Middle Updater.

### F01.6 và F02.1 · Driver trực tiếp và tích hợp · 17/12/2026

- [x] Windows x64 debug · 96/96 test Rust và 79/79 test desktop đạt, không bỏ qua test nào. Kiểm tra định dạng đạt. Clippy còn ba cảnh báo cũ tại rtsp.rs, camera_probe.rs và studio.rs.
- [x] Live View nhận đúng khung JPEG từ máy chủ thử cùng IP, từ chối URL khác IP, bỏ nguồn và giữ điều khiển mô phỏng ở trạng thái khóa khi CAM đã được gán.
- [x] Đóng gói NSIS debug. SHA-256 của bộ cài `Middle Control_0.1.0_x64-setup.exe` là `E6CC1FC4C9AD876E43E92A53C8D1F76CB13E637AB220B04D5EA3725FA5043145`.
- [ ] Thử [từng driver và tích hợp trên thiết bị thật](./docs/F01-kiem-thu-camera.md#mở-rộng-driver-ip-và-tích-hợp). Ghi rõ model, firmware và quyền truy cập. Kiểm tra kết quả trên camera sau khi switcher xác nhận lệnh ATEM.

### F01.6 · Canon XC, Panasonic AW và API theo CAM · 17/12/2026

- [x] Đối chiếu phạm vi chức năng của CanonXcDriver và PanasonicAwDriver trong bản 4.2.0. Đã ghi [các lệnh và giới hạn cần thử](./docs/F01-kiem-thu-camera.md#canon-xc-và-panasonic-aw-trực-tiếp).
- [x] Rust 85/85. Máy chủ HTTP giả lập kiểm tra lệnh, phản hồi từ chối, chế độ thủ công, giới hạn, đọc lại, đổi model hoặc firmware và chặn ghi khi đổi CAM. Cargo fmt đạt. Clippy còn ba cảnh báo cũ, kiểm tra với -D warnings chưa đạt.
- [x] Build React và NSIS Windows x64 debug đạt. SHA-256 bộ cài `6ABE1C84B056D3089CD21B6B5DBAD351307F88DD7ED52B9ABC09F7F9CD5F092E`. Desktop 74/74 và 1/1 bài bổ sung chạy riêng cho tám loại camera qua hai cổng API. Kiểm tra panel dùng IPC giả lập.
- [ ] Chờ thử trên máy thật. Ghi model, firmware, quyền HTTP, vị trí sau khi ống kính dừng, số ô preset AW và kết quả khôi phục. Kiểm tra riêng ánh xạ CAM trong ứng dụng gốc.

### F02.1 · Chuyển động APC-R V2 trực tiếp · 16/12/2026

- [x] Đối chiếu `GimbalDriver`, `ApcrV2Link.SendVelocity`, `TryDiscrete`, `ApcrRestClient` và bộ mã hóa trong MiddleControl.Runtime 4.2.0. Ghi [định dạng và quy trình kiểm thử](./docs/F01-kiem-thu-camera.md#điều-khiển-apc-r-v2-trực-tiếp).
- [x] Rust 80/80, gồm chín bài V2. Chạy lại nhóm V2 25 lần đều đạt. Kiểm tra gói bốn trục, chuỗi dừng khi nhả nút và khi đóng phiên đang chạy, chặn lệnh đến muộn, mất CAN, dữ liệu cũ, trạng thái ngủ, giới hạn tốc độ và sáu lệnh REST trên loopback. Cargo fmt đạt. Clippy còn ba cảnh báo có sẵn.
- [x] Desktop 74/74 trước thay đổi cuối về thứ tự xử lý khi gửi Stop lỗi. Đã build lại React và NSIS Windows x64 debug, chạy lại 5/5 bài liên quan trên bản cuối. SHA-256 bộ cài `7A8003B10BDB9FE146E9EBA82ECB11360E08305A6248DA928062F96050743851`. Bài WebView2 dùng IPC giả lập đã thử giữ và nhả nút, bàn phím, Stop, xác nhận ActiveTrack, mất CAN, mất luồng và đổi CAM.
- [ ] Chờ thử APC-R và gimbal thật. Gói UDP không xác nhận việc máy đã dừng. Mã HTTP thành công chỉ cho biết thiết bị đã nhận yêu cầu.

### F02.1 · APC-R telemetry V2 trực tiếp · 16/12/2026

- [x] Đối chiếu bộ mã hóa và giải mã của bản Windows 4.2.0. Ghi [cấu trúc gói và mẫu tổng hợp](./docs/F01-kiem-thu-camera.md#apc-r-telemetry-v2-trực-tiếp). Không cần chạy ứng dụng gốc để nhận dữ liệu V2.
- [x] Rust 75/75. Chạy lặp nhóm bốn bài V2 thêm 25 lần đều đạt. Thử đăng ký và gia hạn trên UDP loopback, lọc IP và CRC, thứ tự gói qua 65535 → 0, ngắt CAN, trạng thái ngủ, hết hạn và đóng đúng phiên. Cargo fmt đạt. Clippy còn ba cảnh báo cũ.
- [x] Desktop 74/74. Build React và bộ cài NSIS Windows x64 debug thành công. Bài panel WebView2 dùng IPC giả lập đã kiểm tra mất luồng, đăng ký lại và đổi CAM.
- [ ] Chờ thử trên APC-R thật. Chưa xác nhận tương thích với firmware cụ thể.

### F01.6 và F02.1 · AIDA, Telycam, Sony và APC-R · 16/12/2026

- [x] Rust 71/71. Đã thử bảng động AIDA qua HTTP loopback, mã VISCA tracking Telycam, nhiều lệnh trong một phiên Sony mô phỏng và hủy phiên khi đổi panel. Clippy còn ba cảnh báo cũ.
- [x] Desktop 74/74 trên bản cuối, gồm hai bài panel có giả lập IPC. Đã sửa cách chọn ô vị trí tracking trong test và chạy lại toàn bộ. Cargo fmt và git diff --check đạt.
- [x] Build React và NSIS Windows x64 debug thành công. Sony SDK khởi tạo và giải phóng tại máy với mã thoát 0, chưa kết nối thân máy.
- [ ] Chờ kiểm thử thiết bị theo [biên bản F01](./docs/F01-kiem-thu-camera.md#panel-điều-khiển-sáu-nhóm). Ghi model, firmware, cổng, kết quả trên máy và sau khi khôi phục. Đã bổ sung phân tích V2 ở mục trên, còn chờ gói thật.

### F01.6 và F02.1 · Điều khiển sáu nhóm · 15/12/2026

[Hướng dẫn kiểm thử panel](./docs/F01-kiem-thu-camera.md#panel-điều-khiển-sáu-nhóm). Kiểm thử tự động dùng TCP, UDP và HTTP trên loopback cùng WebView2 có giả lập IPC mạng. Chỉ đánh dấu phần triển khai phần mềm. Mọi kết quả theo model và firmware vẫn chờ thử máy thật.

- [x] Rust 66/66, gồm kiểm tra sai CAM, giới hạn lệnh, Stop, phản hồi sai giá trị và đăng nhập. Cargo fmt đạt. Clippy còn ba cảnh báo có sẵn.
- [x] Desktop 73/73 trước khi bổ sung bước PT trực tiếp và bài kiểm thử thứ hai cho panel. Sau khi đóng gói lại, chạy 5/5 bài liên quan trên bản cuối, gồm cả hai bài panel cho đủ sáu nhóm.
- [x] Build Windows x64 debug NSIS. Khởi tạo và giải phóng Sony SDK cục bộ thành công, mã thoát 0. Chưa kết nối thân máy.

### F01.6 và F02.1 · Driver theo hãng và APC-R · 15/12/2026

Commit [63b998b](https://github.com/Baohaiyan18/RecMediaMiddle/commit/63b998b86ee87aa1fef62d298cf9df9d0217d437). Đối chiếu bản Windows Middle Control 4.2.0+5a820b1 cài trên máy, gồm PanasonicP2Client, ViscaVendorProfile, AidaModels, TelycamModels, SonyDescriptorClient, SonySdkHost và ApcrRestClient. Không đưa mã nguồn tham chiếu, DLL hay firmware vào repo. [Biên bản sáu đường thử](./docs/F01-kiem-thu-camera.md#sáu-đường-thử-bổ-sung-ngày-15122026) ghi rõ điều kiện và giới hạn.

- [x] Rust 58/58. Loopback kiểm tra P2, REST Tail 2, UDP và REST APC-R. Kiểm tra thêm bảng VISCA, XML Sony, lọc phản hồi theo MAC và xử lý lỗi khi mất một đường kết nối.
- [x] Desktop 72/72 trước khi thêm tùy chọn REST Tail 2 và tách hàm gộp trạng thái APC-R. Ca sáu nhóm dùng phản hồi giả lập, lưu và đổi loại qua registry thật.
- [x] Build React và NSIS Windows x64 MSVC debug. Chạy lại 8/8 ca camera và APC-R đạt trên EXE cuối có SHA-256 `F251C1C6020186E8A70BA325CCB59190AC2BE9D2DCD32213EF69AB422F0D325F`. Định dạng Rust đạt. Clippy còn ba cảnh báo như lượt trước.
- [x] Khởi tạo và giải phóng Sony SDK trên Windows bằng DLL cài sẵn. Chưa thử kết nối máy Sony.
- [ ] Kiểm thử trên LAN thật, ghi từng model, firmware, cổng, phạm vi quyền và kết quả đọc lại. Không ghi mật khẩu vào biên bản.

### F01.6 · Lấy nét AW, Canon XC và báo cáo VISCA · 15/12/2026

Commit triển khai [dbe9913](https://github.com/Baohaiyan18/RecMediaMiddle/commit/dbe9913). Clippy còn ba cảnh báo về số tham số camera_probe, biểu thức unit trong RTSP và phép chia dư trong studio.

- [x] Build React và bộ cài NSIS Windows x64 MSVC, Middle Control 0.1.0 debug. SHA-256 của EXE chạy test là `4D56DF443C476EEB644841E1A62C1CD586B758D7009A04F02C4D96C22D37DE5D`.
- [x] Định dạng Rust và 48/48 test đạt. HTTP giả lập kiểm tra hai chiều lấy nét AW, trạng thái cũ, lỗi phản hồi và Canon XC. UDP giả lập kiểm tra sáu truy vấn, cổng nguồn riêng và kết quả một phần.
- [x] Desktop đạt 71/71 trên bản debug. Hai ca desktop chạy lại riêng đạt 2/2, gồm [khôi phục chế độ AW](./docs/camera-aw-focus.png) và báo cáo VISCA với firmware, ROM, lỗi từng trường. Dữ liệu mô phỏng.
- [ ] Thử trên máy thật theo [biên bản F01](./docs/F01-kiem-thu-camera.md). Ghi rõ điểm nét sau khi khôi phục, serial, phiên bản và cổng từng máy.

### F01.6 · PTZOptics, ống kính Panasonic AW và VISCA · 14/12/2026

- [x] Đóng gói React và NSIS cho Windows x64 MSVC, Middle Control 0.1.0 debug. SHA-256 của EXE chạy test là `812D9B1F0278E84DD9C69C39966671412C6EC3EDBCC20CECB17A331AD24AAA75`.
- [x] Định dạng Rust và 46/46 test đạt. HTTP trên loopback kiểm tra JSON PTZOptics, các lệnh AW và trường hợp focus lỗi nhưng vẫn đọc được iris. UDP kiểm tra header truy vấn phiên bản, đọc ROM và phản hồi từ chối lệnh.
- [x] Desktop đạt 69/69 ở lượt toàn bộ. Lượt riêng trên cùng EXE đạt 3/3 gồm ca PTZOptics mới, ca Generic VISCA và ca chọn thông số đã mở rộng. Kiểm tra đổi loại, đổi giao thức, xóa kết quả cũ và từ chối thông số lạ. [Ảnh kết quả VISCA](./docs/camera-visca-probe.png) dùng dữ liệu mô phỏng.
- [ ] Đối chiếu với máy thật theo [biên bản F01](./docs/F01-kiem-thu-camera.md). Ghi riêng mã ROM và phiên bản firmware trên máy.

### F01.6 · Đọc trạng thái camera IP · 14/12/2026

- [x] Build React và đóng gói NSIS, Middle Control 0.1.0 debug, Windows x64 MSVC. SHA-256 của EXE chạy test là `70811F1C823EDA7D048BE38BC898915BE05C7C984ACAEC422C1B272E81EE4A00`.
- [x] Định dạng Rust đạt, 44/44 test Rust đạt. Máy chủ HTTP và UDP trên loopback kiểm tra đường dẫn, phản hồi theo hãng, lỗi xác thực, chuyển hướng, giới hạn kích thước, trường thiếu hoặc trùng, WB không có dữ liệu và hai kiểu gói VISCA.
- [x] Desktop đạt đủ 69 ca qua hai lượt trên cùng EXE. Lượt toàn bộ đạt 67/69. Sửa hai bộ chọn WebView2 cho tiêu đề mạng và ô chọn card, chạy lại Overview đạt 16/16. Đã thử từ chối phiên cũ và card sai qua Rust, [phản hồi Canon XC mô phỏng](./docs/camera-probe.png), xóa kết quả khi lỗi xác thực, đổi giao thức và bỏ chọn card.
- [ ] Chờ kiểm thử LAN theo [biên bản F01](./docs/F01-kiem-thu-camera.md). Chỉ đọc khi người dùng yêu cầu. Model, phiên bản và serial do thiết bị trả về, chưa xác thực phần cứng. Không tự lưu, đổi CAM, ghi thiết lập hay cập nhật firmware.

### F01.5 · Generic VISCA over IP · 14/12/2026

- [x] Build React, Tauri debug Windows x64 MSVC và bộ cài NSIS. SHA-256 của EXE chạy test là 042DC328167C51102AF2B099C66E47B6AD61527721A19B40B54AB915931AA9B7.
- [x] Kiểm tra định dạng và 39/39 test Rust đạt. Camera UDP trên loopback mô phỏng đọc, đổi, khôi phục, gói sai số thứ tự, trạng thái cũ, lỗi giao thức và mất phản hồi. Kiểm tra không phát lại lệnh khi hết hạn.
- [x] Desktop đạt đủ 68 ca qua hai lượt. Lượt toàn bộ đạt 67/68, ca VISCA mới chọn trùng hai phần tử trên giao diện. Sửa bộ chọn và chạy lại toàn bộ Overview đạt 15/15, gồm kiểm tra Rust từ chối phiên bản cũ và card sai, WebView2 mô phỏng đọc, đổi, khôi phục và khóa điều khiển khi mất phản hồi.
- [ ] Chờ kiểm thử thiết bị trên LAN. Chưa xác minh tương thích với model hoặc firmware cụ thể.

### F01.7–8 · Kiểm tra lại serial khi xác nhận cập nhật ONVIF · 14/12/2026

- [x] Build React và đóng gói NSIS thành công trên Windows x64, Middle Control 0.1.0 debug, Rust MSVC. SHA-256 của EXE chạy test là `3B37531B32C436C32F0EE43C2D79AD95BC6B75C7C72C469216D899C9D5783B2C`.
- [x] Định dạng Rust đạt, 36/36 test Rust đạt.
- [x] Desktop đạt 67/67. WebView2 mô phỏng phản hồi ONVIF và lưu qua Rust. Kiểm tra khóa cập nhật khi chờ phản hồi, khi serial đổi sau lần tìm và khi camera yêu cầu xác thực sau lần đọc khớp. Đọc lại đúng, nhập serial trên nhãn và xác nhận đổi IP từ `192.0.2.84` sang `192.0.2.85`. Mở lại vẫn giữ UUID, serial và CAM 3.
- [ ] Chờ kiểm thử trên LAN thật theo [biên bản F01](./docs/F01-kiem-thu-camera.md). Serial do thiết bị tự khai báo. Kết quả đọc chỉ phản ánh thời điểm kiểm tra.

### F01.7–8 · Đổi card mạng và xác nhận xóa UUID · 14/12/2026

- [x] Build React và đóng gói NSIS thành công trên Windows x64, Middle Control 0.1.0 debug, Rust MSVC. SHA-256 của EXE chạy test là `D419AFD85A3D5C8B4079A003C1D172FAA5B937A4D7C875C076BFFF339E959787`.
- [x] Định dạng Rust đạt, 36/36 test Rust đạt. Camera có UUID chưa gán CAM từ chối đổi IP khi thiếu hoặc sai IP cũ. Xác nhận đúng mới xóa UUID.
- [x] Desktop đạt 67/67. WebView2 dùng ONVIF mô phỏng và lưu qua Rust. Đã thử bỏ chọn và làm mới card, giữ IP nhập tay, hủy đổi IP để giữ UUID rồi xác nhận đổi IP và kiểm tra camera vẫn chưa gán CAM.
- [ ] Kiểm tra với card mạng và camera thật theo bước 8 trong [biên bản F01](./docs/F01-kiem-thu-camera.md#kiểm-tra-phát-hiện-và-kết-nối-lại).

### F01.7–8 · Đối chiếu serial khi gán CAM · 14/12/2026

- [x] Build React và đóng gói NSIS thành công trên Windows x64, Middle Control 0.1.0 debug, Rust MSVC. Kiểm tra định dạng Rust đạt, 35/35 test Rust đạt. SHA-256 của EXE chạy test là `AEF97546B9F153D5FC2EED2F3396C9CEF335F56B4E4B82D88A50523DEB094657`.
- [x] Desktop đạt 66/66. WebView2 mô phỏng ONVIF, Rust lưu liên kết CAM. Gán ngoại tuyến vào CAM 3, chọn card rồi thử chuyển sang CAM 4. Nút xác nhận bị khóa khi chờ, sai serial và gặp lỗi xác thực. Hủy giữ CAM 3. Đọc lại khớp và xác nhận chuyển thành công sang CAM 4.
- [ ] Thử trên LAN thật theo bước 7 trong [biên bản F01](./docs/F01-kiem-thu-camera.md#kiểm-tra-phát-hiện-và-kết-nối-lại). Serial ONVIF do thiết bị tự khai báo.

### F01.7–8 · Đọc serial tại IP đã lưu · 14/12/2026

- [x] Build React và Tauri debug trên Windows x64, Rust MSVC. Kiểm tra định dạng Rust và 35/35 test Rust đạt. SHA-256 của EXE chạy test là `1272CC0316A6FCCE2CB670097197B7AEB24E69AC5D48D42C206EA471CB313ADA`.
- [x] Desktop đạt 65/65, đóng gói NSIS thành công. WebView2 dùng ONVIF mô phỏng và lưu qua Rust thật. Hai lần đọc đều gửi đến IP đã lưu. Lần đầu khớp, lần sau sai serial khi tìm kiếm không có phản hồi. CAM 3 và serial nhập tay giữ nguyên. Sửa IP ẩn kết quả cũ.
- [ ] Thử trên LAN thật theo [biên bản F01](./docs/F01-kiem-thu-camera.md). Serial do camera tự khai báo.

### F01.7–8 · Đổi IP thủ công và đọc serial ONVIF · 14/12/2026

- [x] Build React, kiểm tra định dạng Rust, 35/35 test Rust và đóng gói NSIS thành công trên Windows x64, Middle Control 0.1.0 debug, Rust MSVC. SHA-256 của EXE chạy test là `714E8005EFA740B4D4322973307DB72EB6C44A6DC1CF7E392872F47D55A41EEB`.
- [x] Desktop đạt 64/64. WebView2 dùng ONVIF mô phỏng và lưu qua Rust thật. Kiểm tra cả ba lần đọc đều gửi đến IP mới, khóa xác nhận khi chờ, sai serial và lỗi xác thực sau lần sai. Đọc lại khớp và nhập đúng serial mới xác nhận được. CAM 3 vẫn giữ nguyên.
- [ ] Thử trên LAN thật theo [biên bản F01](./docs/F01-kiem-thu-camera.md). Đọc ONVIF là tùy chọn. Nếu chưa chọn card hoặc lần đọc đầu gặp lỗi, vẫn có thể đối chiếu nhãn thủ công.

### F01.7–8 · Tự đối chiếu serial ONVIF · 14/12/2026

- [x] Build React, kiểm tra định dạng Rust và đóng gói NSIS trên Windows x64, Middle Control 0.1.0 debug, Rust MSVC. SHA-256 của EXE chạy test là `40BDC4F87C54A24FE556ABC704D2C89FBD4AE273897A7BB208BC350AB8139A28`.
- [x] Rust đạt 35/35, gồm đọc thông tin qua HTTP cục bộ và kiểm tra serial khi cập nhật IP hoặc UUID.
- [x] Desktop đạt 63/63. WebView2 dùng ONVIF mô phỏng, lưu qua Rust thật. Kiểm tra tự đọc khi IP và UUID giữ nguyên, khi thiếu UUID và khi đổi IP. Không tự đọc khi xung đột. Thử phản hồi chậm, sai serial, lỗi xác thực, đọc lại khớp và giữ CAM 3 sau khi mở lại.
- [ ] Thử trên LAN thật theo [biên bản F01](./docs/F01-kiem-thu-camera.md). Serial do camera tự khai báo. Nếu lần đọc đầu bị lỗi, vẫn có thể đối chiếu nhãn thủ công. Nếu đã phát hiện sai serial trong cùng kết quả, lỗi đọc lại không mở khóa cập nhật.

### F01.7–8 · Đọc serial ONVIF · 14/12/2026

- [x] Build React, kiểm tra định dạng Rust và đóng gói NSIS trên Windows x64, Middle Control 0.1.0 debug, Rust MSVC. SHA-256 của EXE chạy test là `18B98DE2EBE9F22EB5E935B472B58C962DFA6FA5E062C627E5846951CE783F2E`.
- [x] Rust đạt 35/35. Thử HTTP với máy chủ cục bộ, kiểm tra mạng con, serial thiếu hoặc mâu thuẫn, lỗi xác thực, chuyển hướng và phản hồi quá 64 KiB.
- [x] Desktop đạt 62/62. Với ONVIF mô phỏng, kiểm tra model, firmware, serial khớp và khác bản ghi, khóa cập nhật khi sai serial và giữ CAM 3 sau khi xác nhận rồi mở lại.
- [ ] Chờ thử trên LAN thật theo [biên bản F01](./docs/F01-kiem-thu-camera.md). Chỉ hỗ trợ HTTP cổng 80 tại `/onvif/device_service` cùng mạng con, không dùng địa chỉ link-local, không gửi thông tin đăng nhập và chờ tối đa 3 giây. Nếu không đọc được, vẫn có thể đối chiếu nhãn thủ công. Serial tự khai báo chưa xác thực danh tính phần cứng.

### F01.7–8 · Đối chiếu serial thủ công · 14/12/2026

- [x] Build React, kiểm tra định dạng Rust và đóng gói NSIS thành công trên Windows x64, Middle Control 0.1.0 debug, Rust MSVC. SHA-256 của EXE chạy test là `9D4D1CCC82D514AADC1A7856536F5B737054B6836830A4277619F347E72938EE`.
- [x] Rust đạt 31/31. Kiểm tra giới hạn 64 ký tự, loại ký tự điều khiển, chặn thiếu hoặc sai serial và giữ serial sau khi đổi IP và bổ sung UUID.
- [x] Desktop đạt 62/62 trên bản cuối. Với ONVIF mô phỏng, thử sai serial, xác nhận đúng, mở lại để kiểm tra serial, UUID và CAM 3, đổi IP thủ công rồi xóa serial. Đã sửa lỗi mở nhầm hộp nhập serial khi gán CAM. Trên cùng EXE, lượt trước đạt 61/62 do WF-P04 mất focus tại Start cue. Ca này đạt 3/3 khi chạy riêng và đạt khi chạy lại toàn bộ.
- [ ] Chờ thử trên LAN thật theo [biên bản F01](./docs/F01-kiem-thu-camera.md). Serial do người dùng nhập, ứng dụng chưa xác minh được danh tính qua mạng.

### F01.7–8 · Kiểm tra lại camera đã lưu · 14/12/2026

- [x] Build React, kiểm tra định dạng Rust và đóng gói NSIS thành công trên Windows x64, Middle Control 0.1.0 debug, Rust MSVC. SHA-256 của EXE chạy test là `7BC7C8AAE58AD644637B5F8B437570000BA9D98E31F574C37E7FF3538F50E9CF`.
- [x] Rust đạt 30/30. Khi một IP trả về nhiều UUID hoặc có cả phản hồi thiếu UUID và phản hồi có UUID, đánh dấu xung đột trên IP đó và các IP có cùng UUID.
- [x] Desktop đạt 62/62. WebView2 mô phỏng card mạng và phản hồi ONVIF, dùng Rust để lưu dữ liệu. Thử bổ sung UUID, so khớp, thiếu UUID, xung đột tại IP mới, IP cũ vẫn trả lời và xác nhận đổi IP. Sau khi không nhận được phản hồi, mở lại ứng dụng vẫn thấy IP mới, UUID và CAM 3.
- [ ] Chờ kiểm tra LAN và danh tính phần cứng trên máy thật theo [biên bản F01](./docs/F01-kiem-thu-camera.md).

### F01.7–8 · Đối chiếu UUID ONVIF · 14/12/2026

- [x] Build React, kiểm tra định dạng Rust và đóng gói NSIS thành công trên Windows x64, Middle Control 0.1.0 debug, Rust MSVC. SHA-256 của EXE chạy test là `6C8D494AFBB5084615EF38ED4FEF69AEB89D0B215360589416BD7A8DE48B0C75`.
- [x] Rust đạt 29/29. Kiểm tra UUID thuộc đúng phản hồi video, từ chối UUID trùng hoặc sai, IP cũ sai và phiên bản cũ. Kiểm tra giữ CAM 3 qua hai lần cập nhật và đọc lại cấu hình. Đổi IP thủ công sẽ xóa UUID cũ.
- [x] Desktop đạt 61/61 trên bản cuối. WebView2 dùng phản hồi ONVIF mô phỏng và lưu qua Rust. Đã thử xung đột UUID trên hai IP, hủy rồi xác nhận đổi IP, thay UUID tại cùng IP và giữ CAM 3. Lượt đầu đạt 60/61. Đã sửa test UI-06 để chờ nút Enquiry bật sau khi nối lại CAM rồi mới nhấn Enter.
- [ ] Chờ đối chiếu trên LAN thật. UUID do thiết bị tự khai báo, chưa xác minh danh tính phần cứng. Ở bản đầu, nếu thiếu UUID hợp lệ hoặc có nhiều UUID khác nhau tại cùng IP, chỉ dùng IP. Bản kiểm tra lại ở trên đã tách riêng trường hợp xung đột. Khi nhiều IP cùng khai báo một UUID, giao diện báo xung đột và không đề xuất cập nhật.

### F01.7–8 · Tìm camera ONVIF · 14/12/2026

- [x] Build React, kiểm tra định dạng Rust và đóng gói NSIS thành công trên Windows x64, Middle Control 0.1.0 debug, Rust MSVC. SHA-256 của EXE chạy test là `977AD1701C68E0BCE04832CB97CE5A5A79FD718D2E9756BFCBC37A5019056D57`.
- [x] Rust đạt 27/27. Test UDP loopback gửi hai phản hồi cùng IP và nhận một kết quả. Test XML loại phản hồi sai mã truy vấn, sai namespace, sai loại thiết bị hoặc không đọc được.
- [x] Desktop đạt 61/61. Test giao diện ONVIF trên WebView2 dùng card và phản hồi mô phỏng, lưu bằng Rust thật. Tìm hai lần, chọn IP, lưu khi chưa gán CAM, tìm lại và nhập trùng IP thủ công.
- [ ] Trên LAN thật, chọn card và kiểm tra camera trả lời trong 3 giây. Ghi model, firmware và IP nguồn. Tắt camera, tìm lại và mở lại ứng dụng để xác nhận bản ghi đã lưu vẫn còn. Kết quả tìm kiếm chưa xác minh danh tính hay khả năng điều khiển.

### F01.7 · Chọn card mạng · 14/12/2026

- [x] Build React, kiểm tra định dạng Rust và đóng gói NSIS thành công trên Windows x64, Middle Control 0.1.0 debug, Rust MSVC. SHA-256 của EXE chạy test là `843F8B7D9D086B7C5C22F4CC1393BDD19E0BF27F52947D2BFBD5CD5F970DD6B0`.
- [x] Rust đạt 25/25. Test Windows đọc danh sách IPv4 đang hoạt động và thử mở socket UDP cục bộ trên từng địa chỉ trả về, không gửi gói tin.
- [x] Desktop đạt 60/60. Đã thử các tiền tố /0, /20, /31, /32, cảnh báo trùng IP của card, làm mới danh sách, giữ lựa chọn khi chuyển từ camera sang APC-R và lưu thiết bị chưa gán CAM khi tắt Pro.

### Hồi quy F02.1 và đổi IP thủ công · 14/12/2026

- [x] Build React và đóng gói NSIS thành công trên Windows x64, Middle Control 0.1.0 debug, Rust MSVC. SHA-256 của EXE chạy test là `7EB047B9C29EC7787918EC39A43182687FE2C7EA6E2E768FD86B24504587F98B`.
- [x] Rust đạt 24/24. Đã kiểm tra cấu hình cũ, gán độc lập, IP trùng, sai IP cũ và phiên bản danh sách hết hiệu lực.
- [x] Desktop đạt 58/58 khi chạy lại toàn bộ trên cùng EXE. Lượt đầu đạt 54/58. Đã sửa test để chờ WebView2 nhả tệp, chờ trạng thái cue hiển thị và tính đến sai số làm tròn DPI và tọa độ. Đã thử hủy và xác nhận đổi IP camera, đổi IP APC-R rồi bỏ gán mà camera vẫn giữ CAM 3.
- [ ] Chờ kiểm thử thiết bị thật cho VISCA, nhận diện phần cứng và trạng thái LAN/gimbal APC-R.

### Ca kiểm thử

| Ca kiểm thử | Kết quả cần đạt |
|---|---|
| Bỏ trống IP, nhập `192.168.1.999`, bấm Cancel hoặc Esc | Không tạo bản ghi. Lỗi nhập liệu có hướng dẫn sửa. |
| Thử lần lượt 14 loại, lưu và mở lại | Mã loại và nhãn khớp lựa chọn. Không tự chuyển về Canon. |
| Bấm Add liên tiếp, nhập lại IP đã lưu hoặc đổi sang IP trùng | Chỉ tồn tại một bản ghi cho cùng endpoint. |
| Gán CAM đang dùng rồi hủy thay thế | Camera, gimbal và mapping cũ giữ nguyên. |
| Sai xác thực, sai loại, hết thời gian chờ | Hiển thị nguyên nhân khi xác định được. Không báo kết nối thành công. |
| Mở cấu hình cũ, chạy chế độ mô phỏng, bật và tắt Pro | Luồng ghép SIM, Overview, panel và mapping hiện có vẫn hoạt động theo chế độ. |

Thêm kiểm thử Rust cho lưu, khôi phục, phát hiện trùng và phiên kết nối. Bổ sung ca giao diện vào bộ kiểm thử desktop hiện có. Chạy từ thư mục `desktop` theo [hướng dẫn build Windows](./README.md#L10) sau khi triển khai:

```powershell
npm run build
cargo test --manifest-path src-tauri/Cargo.toml --locked
npm run tauri build -- --debug --bundles nsis
npm run test:desktop
```

Khi bàn giao từng mốc, ghi phiên bản build, kết quả kiểm thử, ảnh giao diện và các mục còn chờ. Với phần cứng, ghi thêm model, firmware, giao thức và giá trị đọc lại. Chỉ đánh dấu hoàn thành phần điều khiển thật khi có bằng chứng từ thiết bị.
