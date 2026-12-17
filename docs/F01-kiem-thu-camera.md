# F01 · Kiểm thử camera theo model và firmware

Làm lần lượt theo [hướng dẫn kiểm thử thiết bị thật từng bước](./Huong-dan-test-thiet-bi-that.md). Tài liệu này giữ chi tiết giao thức và các bảng kết quả.

Chưa có kết quả từ thiết bị thật. Các dòng dưới đây dành cho lần thử đầu tiên. Ưu tiên máy VISCA có sẵn cho F01.5, tiếp theo là Canon CR-N và Panasonic AW khi có máy. Mã nhóm lấy từ [danh mục camera](../desktop/src/camera-types.json). Dòng F01.5 dùng loại Generic VISCA over IP do dự án bổ sung.

## Bảng kết quả

Mỗi tổ hợp model, firmware và đường điều khiển có một dòng riêng. Khi có máy, điền model cụ thể và phiên bản đọc trên máy, thay đường điều khiển bằng giao thức thực tế và liên kết tới biên bản. Giữ lại dòng cũ khi đổi firmware.

**—** chưa thử · **Đạt** có bằng chứng đúng model và firmware · **Lỗi** có bước tái hiện · **Không hỗ trợ** có tài liệu hoặc phản hồi xác nhận. Chỉ bật thao tác đã thử đạt. Ghi riêng kết quả video kể cả khi điều khiển được camera.

| Nhóm | Model | Firmware | Đường điều khiển | Kết nối | Đọc trạng thái | Iris | WB | PTZ | Preset | Ghi hình | Video | Biên bản |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| visca_ip (F01.5) | — | — | VISCA qua UDP 52381 | — | — | — | — | — | — | — | — | — |
| canon | — | — | Canon XC · HTTP 80 | — | — | — | — | — | — | — | — | — |
| canon-eos-r | — | — | CCAPI v100 · HTTP 8080 | — | — | — | — | — | — | — | — | — |
| panasonic-aw-cx | — | — | AW CGI · HTTP 80 | — | — | — | — | — | — | — | — | — |
| panasonic-aw-cx | — | — | CX P2 · TCP 49152 | — | — | — | — | — | — | — | — | — |
| lumix | — | — | LUMIX CGI · HTTP 80 | — | — | — | — | — | — | — | — | — |
| blackmagic | — | — | REST trực tiếp · HTTP 80 | — | — | — | — | — | — | — | — | — |
| blackmagic | — | — | Qua input ATEM | — | — | — | — | — | — | — | — | — |
| sony | — | — | Sony CGI · HTTP 80 nếu máy hỗ trợ | — | — | — | — | — | — | — | — | — |
| sony | — | — | Camera Remote SDK · đọc thông tin qua HTTP 64321 / 18080 | — | — | — | — | — | — | — | — | — |
| sony-legacy | — | — | Sony CGI · HTTP 80 nếu máy hỗ trợ | — | — | — | — | — | — | — | — | — |
| z-cam | — | — | HTTP 80 · thử /info | — | — | — | — | — | — | — | — | — |
| ptzoptics | — | — | Move 4K / Link 4K · HTTP 80 hoặc VISCA | — | — | — | — | — | — | — | — | — |
| obsbot | — | — | Tail 2 REST · HTTP 80 | — | — | — | — | — | — | — | — | — |
| obsbot | — | — | OBSBOT VISCA | — | — | — | — | — | — | — | — | — |
| birddog | — | — | REST · HTTP 8080 | — | — | — | — | — | — | — | — | — |
| aida | — | — | AIDA VISCA | — | — | — | — | — | — | — | — | — |
| telycam | — | — | Telycam VISCA | — | — | — | — | — | — | — | — | — |

## F01.6 · Đọc thử theo giao thức

1. Lưu thiết bị, mở IP trong **Controllers → Cameras** và chọn card cùng mạng con ở **Kiểm tra mạng IPv4**. Có thể thử khi chưa gán CAM.
2. Đối chiếu **Giao thức kiểm tra** với tài liệu đúng model. Bấm **Đọc trạng thái camera**. Ghi lại thông số trên máy và so với [kết quả hiển thị](./camera-probe.png). Ảnh minh họa dùng phản hồi mô phỏng.
3. Khi có serial đã lưu và giao thức trả về serial khác, ứng dụng báo lỗi. Nếu thiếu serial, kiểm tra nhãn thiết bị hoặc đọc ONVIF riêng. Đổi card, đổi giao thức hoặc sửa IP phải xóa kết quả cũ.
4. Rút mạng và bấm đọc lại. Ghi lỗi, nối lại và bấm đọc lần nữa. Kết quả là ảnh chụp trạng thái tại thời điểm đọc. Không có giám sát liên tục, tự gán CAM hay tự ghi thông số.
5. Các trình đọc HTTP của hãng chỉ dùng GET, tối đa 3 giây và 64 KiB mỗi phản hồi. Không theo chuyển hướng, không gửi mật khẩu. Ghi riêng 401/403, máy yêu cầu HTTPS hoặc ghép cặp và model không hỗ trợ. Giữ nguyên cấu hình bảo mật của máy.

| Đường thử | Trường cần đối chiếu và giới hạn |
|---|---|
| [Canon XC](https://output.nl/u/images/canon-xc-control-protocol-specifications-005.pdf#page=60) | Một lần đọc info.cgi cho nhóm s và c. Đối chiếu model, firmware và các giá trị phơi sáng, khẩu độ, WB, pan, tilt, zoom có trong phản hồi. Giữ đơn vị gốc. So sánh thêm [chế độ và vị trí lấy nét](https://output.nl/u/images/canon-xc-control-protocol-specifications-005.pdf#page=68) nếu có c.1.focus và c.1.focus.value. |
| [Panasonic AW](https://eww.pass.panasonic.co.jp/pro-av/support/content/guide/DEF/UE4/AW-UE4_InterfaceSpecification_V1.00J.pdf#page=30) | QID đọc model AW, tiếp theo QSV đọc phiên bản phần mềm. Ghi rõ thành phần mà model đó báo qua QSV. Đối chiếu [vị trí ống kính AW-UE150A](https://eww.pass.panasonic.co.jp/pro-av/support/content/guide/DEF/UE150A/AW-UE150A_InterfaceSpecification_E.pdf#page=44) qua #GZ, #GF và #GI. Thử tắt nguồn camera ở chế độ chờ và kiểm tra phản hồi --- nếu có. Nếu một truy vấn vị trí lỗi, hai vị trí khác vẫn được đọc. |
| [Canon CCAPI](https://github.com/horshack-dpreview/Canomate/blob/master/canomate.py) | deviceinformation v100 trả về tên sản phẩm, firmware và serial nếu có. |
| [LUMIX](https://github.com/bitfocus/companion-module-requests/issues/402) | getstate cần trả về chế độ. Kiểm tra thêm pin, ghi hình và version nếu có. Chưa ghép cặp LUMIX Tether. |
| [Blackmagic](https://documents.blackmagicdesign.com/DeveloperManuals/RESTAPIforBlackmagicCameras.pdf#page=22) | Đọc sản phẩm và phiên bản, sau đó đọc WB. Nếu bước hai lỗi, giữ kết quả bước một và ghi WB chưa đọc được. Kiểm thử ATEM độc lập. |
| [Sony CGI](https://pro.sony/s3/2018/01/31105634/RCTG001_CGI-Commands_1.0.0.pdf#page=69) | inquiry.cgi với inq=system. Chỉ thử máy hỗ trợ CGI này. Thử SDK riêng cho nhóm Sony mới. Chưa xác nhận tương thích FX9, Alpha hoặc FR7. |
| [Z CAM](https://github.com/imaginevision/Z-Camera-Doc/blob/master/E1/http.md) | /info đọc model và sw theo định dạng E1. Cần xác minh riêng trên E2. |
| [BirdDog](https://birddog.tv/AV/API/) | /about trả về hostname, firmware và serial nếu có. Ghi model từ nhãn, không dùng hostname làm model. |
| [PTZOptics Move 4K / Link 4K](https://docs.ptzoptics.com/resources/http-api/query/get-device-config) | get_device_conf trả về device_model, versioninfo và serial_num nếu có. So sánh cả phiên bản SOC và ARM. Ghi tên thương mại riêng nếu mã model khác nhãn máy. |
| [VISCA](https://docs.ptzoptics.com/docs/cameras/networking/) | Chọn thủ công UDP 1259 không header hoặc UDP 52381 có header. Khi chọn từng thông số, mỗi lần bấm gửi một [truy vấn](https://docs.ptzoptics.com/resources/visca-api/inquiries/), hạn 1,5 giây. Lần lượt chọn zoom, focus, iris, WB, bù sáng ngược và mã hãng/model/ROM. Ghi mã hex gốc, không suy ra f-stop, Kelvin hay phiên bản firmware từ mã ROM. |

### Sáu đường thử bổ sung ngày 15/12/2026

Chọn thiết bị đã lưu và card IPv4 cùng mạng con. Mỗi lần đọc chỉ phản ánh thời điểm bấm. Thử trên mạng thiết bị tin cậy, ngoài buổi phát. Kiểm tra nhãn máy trước khi nhập tài khoản. Không đưa thông tin đăng nhập vào biên bản.

**Panasonic CX.** Chọn Panasonic AW / CX rồi chọn **Panasonic CX · P2 TCP 49152**. Điền tài khoản P2 trên camera. Đối chiếu hãng, model AG-CX/AJ-CX/AJ-UPX và serial. Đọc phiên bản giao thức riêng với firmware trên máy. Giao thức [P2 Device Control, mục 6.1–6.4](https://eww.pass.panasonic.co.jp/pro-av/support/content/guide/DEF/P2Protocol_and_Command.zip) dùng Login và Query env trên cùng kết nối, giới hạn 16 KiB mỗi XML và chờ tối đa 6 giây cho lần đọc. Thử quyền bị từ chối và ngắt mạng. Mật khẩu bị xóa khỏi ô sau khi bấm. Không có lệnh lấy nét AW trong chế độ này.

**OBSBOT Tail 2.** Chọn REST HTTP 80. Kiểm tra tên, MAC, firmware nếu có, đầu ra, ghi hình và chế độ lấy nét theo [bảng endpoint Tail 2](https://github.com/lxman/obsbot-mcp/blob/main/TAIL2-PROTOCOL.md). Đối chiếu từng trường qua giao diện của máy. Kiểm tra lỗi một trường không làm mất tên và MAC. Chỉ dùng GET. Trạng thái RTSP không chứng minh giải mã được video.

**OBSBOT, AIDA và Telycam qua VISCA.** Chọn đúng UDP 1259 không header hoặc 52381 có header, giữ **Đọc theo cấu hình** của hãng. Sau ONVIF, ứng dụng đọc thêm gain và shutter ngoài sáu mục bên dưới. Thời gian chờ khoảng 15 giây, có thể thêm 9 giây khi đọc bảng AIDA. Đối chiếu cả mã hex và giá trị ước tính (≈) với máy. OBSBOT tính phần trăm hành trình focus và mức gain. AIDA đọc `image.frame_rate`, `system.app_version`, tên và serial qua `web.fcgi`, rồi đọc `/js/iris.js` và `/js/common.js` trên HTTP 80. Ứng dụng chỉ phân tích văn bản. Đối chiếu `irisMap` (0–13), `gainMap` (0–15) và shutter (5–21). Thử 25/50 fps với `frameBite25` và 24/30/60/120 fps với `frameBite30`. Mã ngoài bảng máy giữ nguyên. Khi thiếu bảng, kiểm tra dấu ≈ cho iris và shutter mặc định, gain giữ mã thô. Telycam dùng bảng iris 13 mức, shutter từ mã 5 và gain theo bước 2 dB. Mã hãng khác 0x0003 sẽ chặn quy đổi Telycam. Nếu máy có bảng riêng, ghi lại các cặp mã và giá trị đo được. Đọc tracking Telycam trong panel Camera.

**Sony Camera Remote SDK.** Chọn nhóm Sony mới và **Sony Camera Remote SDK**. Bấm **Đọc thông tin Sony** để so sánh MAC, model, firmware và serial từ dd.xml và DigitalImagingDesc.xml. Cổng HTTP 64321 hoặc 18080 chỉ dùng để nhận diện. Nếu máy yêu cầu SSH, nhập tài khoản trên camera. Chỉ để trống cả hai ô khi máy cho phép ghép cặp. Bấm **Thử kết nối Sony SDK** và kiểm tra yêu cầu trên thân máy. Phân biệt kết quả đã nhận thông số và chỉ kết nối thành công. Phiên thử đóng sau khi kiểm tra. Thử đổi máy tại cùng IP giữa hai bước, kiểm tra lệnh bị chặn khi MAC hoặc model đổi.

Trình thử Sony dùng thư mục `%LOCALAPPDATA%\Programs\Middle Control` của bản 4.2.0 đã cài, cần SonySDK và CrAdapter. Kiểm tra SHA-256 của MiddleSonyShim.dll và Cr_Core.dll trước khi nạp. Bộ cài mới không kèm DLL của hãng. SDK chạy trong tiến trình riêng, chờ tối đa 46 giây để sẵn sàng, dùng tuyến Windows sau bước đọc HTTP qua card đã chọn. Kiểm tra tuyến khi máy có nhiều card. Xác nhận ghép cặp thật, quyền SSH và trạng thái sau khi đóng riêng cho từng firmware.

**APC-R.** Trong **Controllers → APC-R devices**, mở IP đã lưu, chọn card rồi bấm **Đọc trạng thái APC-R**. Đọc UDP 2390 từ cổng cục bộ 11582 và HTTP 80 tại /api/v1/status, /api/v1/state. Ghi serial, phiên bản, LAN, Bluetooth, CAN, CAM và tally. Ngắt gimbal khi LAN còn kết nối rồi đọc lại. Khi không có cờ CAN, trạng thái gimbal phải là **Chưa xác minh** kể cả khi Bluetooth đang bật. Thử khi UDP 11582 đã bị chiếm và khi HTTP bị tắt. Kết quả không tự ghi đè liên kết CAM trong ứng dụng. Trong Motion, chọn **APC-R · LAN và CAN trực tiếp**, chọn card và bật **Theo dõi LAN và CAN**. Sau mỗi phản hồi, chờ 2 giây rồi đọc lại. Khi cả hai đường đều lỗi, kiểm tra kết quả cũ bị xóa và theo dõi dừng. Đường này chỉ đọc. Để nhận góc qua UDP, chọn [Telemetry V2 trực tiếp](#apc-r-telemetry-v2-trực-tiếp).

### Đọc tổng hợp VISCA và ONVIF

Chọn cổng UDP theo máy rồi chọn **Tổng hợp VISCA và firmware ONVIF**. Bấm **Đọc trạng thái camera**. ONVIF gửi GetDeviceInformation bằng POST đến HTTP 80 trước. Nếu serial khác bản ghi, ứng dụng dừng. Nếu ONVIF không trả lời, vẫn thử VISCA và hiển thị lỗi ONVIF khi có dữ liệu VISCA. Không dùng kết quả này để xác nhận danh tính phần cứng.

Đối chiếu model, firmware và serial ONVIF với nhãn máy và trang quản trị. Sáu truy vấn VISCA đọc mã hãng/model/ROM, zoom, focus, iris, WB và bù sáng ngược. Kiểm tra phản hồi bị từ chối ở một trường có làm mất các trường khác không. Nếu cả sáu đều lỗi, ghi lỗi VISCA tổng và thử từng trường riêng. Giới hạn chờ là 3 giây cho ONVIF và 1,5 giây mỗi lệnh VISCA.

Với [AIDA PTZ4K-NDI](https://aidaimaging.com/wp-content/uploads/2024/09/PTZ4K-NDI-Operations-Manual.pdf#page=34) và [Telycam TLC-300-IP-12-4K](https://telycam.ru/wp-content/uploads/2024/11/tlc-300-ip-12-4k-manual_1.pdf#page=30), đối chiếu cấu hình UDP 52381 và header trước khi thử. Với [OBSBOT Tail](https://www.obsbot.com/news/june-update-2026), kiểm tra quyền điều khiển và cổng trên máy trước khi chọn VISCA. Ghi riêng từng lệnh bị từ chối hoặc hết hạn. Không áp kết quả cho cả hãng.

### Đổi và khôi phục lấy nét Panasonic AW

1. Thử ngoài thời gian phát sóng. Chọn loại Panasonic AW / CX và card cùng mạng con. Chỉ thử trên AW có hỗ trợ [Focus Mode #D1](https://eww.pass.panasonic.co.jp/pro-av/support/content/guide/DEF/UE160/AW-UE160_InterfaceSpecification_E.pdf#page=66). Đối chiếu IP và nhãn máy. Nếu lưu serial, máy phải cho phép đọc ONVIF trước khi đổi.
2. Bấm **Đọc chế độ lấy nét**. Ghi model QID, phiên bản QSV, chế độ ban đầu và điểm nét. Nếu máy báo sai chế độ, dừng thử.
3. Bấm **Chuyển sang lấy nét…**. Ứng dụng đọc lại QID, QSV và #D1, so với lần đọc trước, gửi #D10 cho thủ công hoặc #D11 cho tự động rồi kiểm tra lại #D1. Đối chiếu kết quả trên máy.
4. Bấm **Khôi phục lấy nét…** và kiểm tra lại. [Ảnh mô phỏng](./camera-aw-focus.png) minh họa nút khôi phục. Thao tác này chỉ trả lại chế độ. Kiểm tra và chỉnh lại điểm nét nếu cần. Đọc mới hoặc đóng hộp thoại sẽ mất mốc ban đầu.
5. Đổi chế độ trực tiếp trên máy sau khi đọc rồi thử bấm chuyển trong ứng dụng. Kiểm tra ứng dụng chặn lệnh. Thử ngắt mạng, xác nhận nút đổi biến mất khi lỗi và không tự gửi lại lệnh. Nếu mất phản hồi sau khi ghi, kiểm tra máy trước khi thử tiếp.

Các tham chiếu trên dùng để thiết kế thử nghiệm. Phiên bản trả về do thiết bị tự khai báo. Tính năng này không cài hoặc cập nhật firmware.

## Canon XC và Panasonic AW trực tiếp

Gán camera vào CAM, chọn đúng đường HTTP 80 và card mạng, rồi bấm **Đọc trạng thái**. Ghi model, phiên bản do máy trả về, giá trị ban đầu và ảnh trên máy. Nếu đã lưu serial, ứng dụng yêu cầu ONVIF trả về đúng serial qua card này. Chỉ thử trên LAN tin cậy và ngoài giờ phát. Hai đường này chưa gửi tài khoản HTTP. Nếu camera yêu cầu xác thực, ghi nhận lỗi và giữ nguyên thiết lập bảo mật.

| Panel | Canon XC | Panasonic AW |
|---|---|---|
| Camera | Bật hoặc tắt AF, đặt vị trí nét khi lấy nét thủ công, chuyển WB sang tự động | Bật hoặc tắt AF và auto iris. Đặt vị trí nét hoặc iris khi chế độ tương ứng đang thủ công |
| Motion | Đặt vị trí zoom theo khoảng máy công bố | Đặt vị trí zoom theo thang AW |
| Presets | Gọi hoặc lưu đầy đủ preset 1–8 nếu hỗ trợ preset/set | Gọi hoặc xác nhận ghi đè preset 1–8, tương ứng 00–07 trên giao thức |

1. Với [Canon XC](https://output.nl/u/images/canon-xc-control-protocol-specifications-005.pdf#page=79), đối chiếu danh sách chế độ và giới hạn trả về từ info.cgi. Panel dùng control.cgi không giữ phiên, ưu tiên 0. Giá trị 0–100% nội suy giữa min và max của thông số. Máy chỉ hỗ trợ zoom theo hướng hoặc thiếu giới hạn sẽ không nhận lệnh vị trí. Thử AF, tắt AF, đặt nét và zoom gần giá trị ban đầu. Kiểm tra WB tự động nếu máy hỗ trợ rồi khôi phục WB trên máy.
2. Với [Panasonic AW-UE160](https://eww.pass.panasonic.co.jp/pro-av/support/content/guide/DEF/UE160/AW-UE160_InterfaceSpecification_E.pdf#page=66), chọn **Panasonic AW** thay cho CX P2 trong Camera. Kiểm tra D1, D3 và ba vị trí AXF, AXI, AXZ. 0–100% tương ứng mã 555–FFF hệ 16. Đây là vị trí điều khiển, không phải trị số khẩu hay độ phóng đại quang học. Dùng ô preset trống, thử hủy trước khi lưu, chừa khoảng trống quanh đầu quay rồi gọi lại. Phản hồi sNN chỉ xác nhận số ô, cần quan sát chuyển động thực tế.
3. Đọc lại sau khi ống kính dừng. Nếu lần đọc ngay sau ghi chưa khớp, panel báo chưa xác nhận và không tự gửi lại. Khôi phục giá trị ban đầu, ghi riêng kết quả cho từng firmware. Thử thay đổi CAM và ngắt mạng giữa hai lần đọc.

### Điều khiển qua Middle Control theo CAM

Cả 14 lựa chọn trong danh mục đều có đường TCP 11580 và 11584. Chọn đường TCP khi cần gửi theo CAM của ứng dụng gốc. Các đường trực tiếp có thể khác nhau theo panel và loại máy. Các phép đọc riêng trong Controllers và thử bù sáng Generic VISCA vẫn độc lập. Đối chiếu số CAM trong cả hai ứng dụng trước khi mở khóa. Đường TCP không kiểm chứng serial hay IP vật lý. Ghi riêng kết quả qua ứng dụng gốc và qua kết nối trực tiếp.

## Mở rộng driver IP và tích hợp

### Kiểm tra từng giao thức

Bắt đầu với một thiết bị ngoài giờ phát sóng. Lưu model, firmware, IP, cổng, card mạng và giá trị ban đầu. Chọn **Đường điều khiển** trên từng panel. Chỉ bật **Đã đối chiếu** sau khi kiểm tra máy đích. Các lệnh dưới đây đang chờ thử trên phần cứng. Dùng ô preset trống, thẻ nhớ thử và để trống vùng chuyển động. Kiểm tra máy trước khi thử lại nếu mất phản hồi.

| Loại | Thao tác trực tiếp cần thử | Kiểm tra sau lệnh |
|---|---|---|
| Canon XC | Chọn chế độ phơi sáng và chỉnh iris, gain, shutter hoặc ND có trong danh sách máy. Pan và tilt từng bước 100 đơn vị, chỉ khi có giới hạn. Gọi preset hoặc xác nhận [lưu toàn bộ thông số](https://output.nl/u/images/canon-xc-control-protocol-specifications-005.pdf#page=99). Thử REC nếu máy công bố f.rec.list. | Đối chiếu số ô và tốc độ preset trước khi gọi. Lệnh lưu có thể thay tốc độ gọi. Không suy ra CR-N có ghi hình từ việc đọc được PTZ. |
| Canon EOS R | [CCAPI v100](https://developercommunity.usa.canon.com/s/article/CCAPI-Function-List) HTTP 8080. Chuyển từng mục Av, Tv, ISO, WB theo thứ tự ability. Record Center gửi recbutton như [Canomate](https://github.com/horshack-dpreview/Canomate/blob/master/canomate.py). | Thử ở đầu và cuối danh sách. Đối chiếu giá trị đọc lại và tệp phim sau khi dừng. |
| Panasonic AW và CX | [AW-UE160](https://eww.pass.panasonic.co.jp/pro-av/support/content/guide/DEF/UE160/AW-UE160_InterfaceSpecification_E.pdf) dùng APC cho bước PT, OGU cho gain, OSL:2B cho WB, OSG:59 và OSL:2E cho shutter. CX P2 bổ sung AgcSw. | Đọc lại mã. Thử gain 0 dB trên AW và đối chiếu 08. Kiểm tra từng model trước khi dùng bảng của UE160. |
| LUMIX | Record Center gửi [video_recstart và video_recstop](https://github.com/gphoto/libgphoto2/blob/master/camlibs/lumix/lumix.c) qua CGI sau getstate. | Kiểm tra ghép cặp trên máy và tệp đã ghi. Chưa tự thực hiện bắt tay riêng của từng đời máy. |
| Blackmagic | [REST v1](https://documents.blackmagicdesign.com/DeveloperManuals/BlackmagicCameraControl.pdf) cho WB, tint, AF một lần, WB tự động, vị trí nét, iris, zoom và REC. | So sánh giá trị đọc lại, đặc biệt khi ống kính làm tròn. Kiểm tra riêng đường ATEM bên dưới. |
| Sony SDK và Legacy | SDK bổ sung ISO thử nghiệm ngoài FX6. Chỉ thử giá trị có trong menu ISO khi máy hỗ trợ. Hai nhóm có tùy chọn [Sony SRG CGI](https://pro.sony/s3/2018/01/31105634/RCTG001_CGI-Commands_1.0.0.pdf#page=46) cho AF, Auto WB và phơi sáng tự động. Bắt buộc truy vấn được trường tương ứng trước khi gửi. Chưa xác minh CGI này trên FX9, Z280 hay Z190. | Kiểm tra ISO thực trên máy. Lệnh Savonar xem [mục riêng](#sony-savonar-qua-sony-sdk). |
| Z CAM E2 | [HTTP E2](https://github.com/imaginevision/Z-Camera-Doc/blob/master/E2/protocol/http/http.md) cho AF, bước nét, REC và các mục ISO, iris, WB kiểu danh sách có quyền ghi. | Kiểm tra mã trả về, thứ tự opts và phiên được trả sau lệnh. Không dùng occupy. |
| PTZOptics, BirdDog và Generic VISCA | Chọn [VISCA](https://docs.ptzoptics.com/resources/guides/visca-api-getting-started/) raw UDP 1259 hoặc có header UDP 52381 theo cấu hình. BirdDog còn hỗ trợ [REST](https://birddog.tv/AV/API/) HTTP 8080, lưu và gọi Preset-1 đến Preset-8. | Thử AF và đọc lại trước khi thử chuyển động. Ghi phạm vi mã được chấp nhận. Xác nhận số preset trên máy. |
| AIDA | Panel đọc VISCA và bảng HTTP. Trước khi ghi iris, shutter, gain, kiểm tra mã thập phân có trong bảng lấy từ máy nếu đọc được. | Thử hai frame rate. Khi thiếu bảng dùng dải cũ, cần đối chiếu bằng tay. |
| OBSBOT | Tail 2 REST có thêm theo dõi người và [vùng ưu tiên AF](https://github.com/lxman/obsbot-mcp/blob/main/TAIL2-PROTOCOL.md) toàn cảnh, khuôn mặt, tiền cảnh. | Thử bật AFC trước khi chọn vùng. Kiểm tra đọc lại sau khi mất chủ thể. |
| Telycam | Trong Record Center chọn web.fcgi. Đọc và giữ sel, timeCnt, mode, loopRec, format như bản 4.2.0. Ghi enable và manual, sau đó đọc lại. | Thiếu trường thiết lập thì dừng. Kiểm tra state và tệp thực trên thẻ. |

### Kết nối, tài khoản và thao tác liên panel

- **Theo dõi trạng thái** trên các đường HTTP không cần mật khẩu, VISCA và ATEM. Chờ 2 giây sau mỗi lần đọc, 5 giây sau lỗi. Rút mạng rồi nối lại. Kiểm tra lệnh cũ không chạy lại và cần xác nhận lại trước khi ghi. Thử với serial ONVIF đã lưu. Không tự đổi IP hay tự mở khóa. Thông tin trên panel là lần đọc gần nhất, không thay thế trạng thái kết nối của toàn bộ ứng dụng.
- **Windows Credential Manager** cho P2, Sony SDK và Telycam. Nhập tên và mật khẩu rồi chọn **Lưu mật khẩu Windows** nếu muốn. Khi mở lại, nhập cùng tên và chọn **Dùng mật khẩu Windows đã lưu**. Thử xóa trước khi đổi IP hoặc xóa thiết bị. Mục lưu tách theo loại, IP, ID bản ghi và tên tài khoản. Có thể dọn các mục cũ trong Windows dưới RecMediaMiddle. Telycam truyền qua HTTP, chỉ dùng LAN tin cậy.
- **Motion** trên XC, AW hoặc VISCA. Cắm một tay cầm, tắt theo dõi định kỳ, mở khóa rồi chọn **Nối tay cầm IP**. Đưa hai trục đầu về giữa. Gạt trái hoặc phải, lên hoặc xuống một lần. Giữ cần không được phát thêm bước. Thử mất tiêu điểm, rút tay cầm và đổi CAM.
- **Automations** trên CAM IP. Lưu bank Preset Sequence rồi chọn đường điều khiển và chạy chuỗi IP. Chạy một lượt theo tốc độ máy, nghỉ ít nhất một giây giữa hai lần gửi. Kiểm tra hủy khi mất tiêu điểm, khi đổi CAM hoặc khi lệnh lỗi. Hủy ngăn các bước kế tiếp, không thu hồi lệnh máy đã nhận. Zoom Loop và Camera Shake chạy trên camera IP theo [mục riêng](#zoom-loop-và-camera-shake-trên-camera-ip).
- **ATEM Link** cho CAM Blackmagic. Máy Windows cần Node.js trên PATH. Chọn card, nhập IPv4 của switcher cùng mạng và số input vật lý, rồi đọc trạng thái qua UDP 9910. Kiểm tra PGM và PVW của M/E 1, WB, tint, iris nếu switcher gửi về. Đối chiếu kết nối camera với input trước khi gửi. Thử WB kèm tint, iris, focus và zoom. ACK chỉ xác nhận gói tại switcher. Dữ liệu ATEM-SIM vẫn tách biệt. Không dùng IP camera để xác định số input. Đồng bộ liên tục xem [ATEM hai chiều](#atem-hai-chiều-liên-tục).
- **Live View hoặc Multi View → Nguồn và OSD**. Nhập URL HTTP(S) JPEG, MJPEG hoặc RTSP cùng IP với camera. Dùng nguồn không chứa thông tin đăng nhập. WebView cần máy chủ cho phép CORS, RTSP cần FFmpeg. Thử URL khác IP, bỏ nguồn, ngắt mạng và đổi thiết bị. Hình ảnh phải độc lập với trạng thái điều khiển. Nguồn được chọn trong phiên.
- **APC-R V2**. Trước khi theo dõi, chọn **Đối chiếu firmware APC-R**. Ghi phiên bản qua REST và UDP nếu khác nhau. Kiểm tra riêng khung V2, CAN và dừng an toàn theo mục bên dưới. Chưa tự chọn định dạng gói theo tên firmware. So sánh với firmware tham chiếu và nạp firmware xem [mục riêng](#firmware-apc-r-và-middle-updater).

### Sony Savonar qua Sony SDK

Bản 4.2.0 có SonySavonarDriver kế thừa NativeCameraDriverBase, gồm jog focus, zoom, phím menu, nút gán, chạm lấy nét, loại shutter và SavonarRtpRelay cho live view. Driver này gửi lệnh qua MiddleSonyShim.dll đã cài. Tên lệnh lấy từ shim (set_menu, press_assignable_button, remote_touch, set_touch_operation, set_area_focus, set_increment_parameter, set_shutter_mode, set_shutter_ecs, preset_load, preset_save, ptz_reset, start_stream, stop_stream). Tên trường trong từng lệnh chưa được xác nhận trên thân máy.

1. Chọn **Sony SDK**, chọn card và bật **Giữ phiên Sony sau lệnh**. Nhập tài khoản SSH nếu máy yêu cầu.
2. Trong Motion, chọn tốc độ jog rồi bấm Zoom hoặc Focus − / +. Luôn bấm **Dừng** sau mỗi lần chạy. Ghi hướng và tốc độ thực tế. FR7 và BRC-AM7 dùng zoomFR7 và focusFR7.
3. Trong Camera, thử từng phím menu, nút gán 1–9, shutter chậm hơn và nhanh hơn, chuyển tốc độ hoặc góc, ECS theo Hz × 1000, vùng lấy nét, chế độ chạm và **Chạm lấy nét** với X, Y theo phần nghìn khung hình. Ghi giá trị trên màn hình máy.
4. FR7 và BRC-AM7: gọi preset 1–100, Reset PTZ, Ngủ và Đánh thức (chỉ FR7). Dùng ô preset đã biết.
5. Live RTP: nhập cổng chuyển tiếp trên máy này, bấm **Mở live RTP**. Ứng dụng mở cổng UDP trên card đã chọn, chỉ nhận gói RTP từ IP camera và chuyển tới 127.0.0.1. Mở trình phát bằng SDP phù hợp. Bấm **Dừng live RTP** hoặc đóng phiên Sony để dừng.

| Model · firmware | Jog zoom/focus và dừng | Menu, nút gán | Chạm lấy nét | Shutter, ECS | Preset FR7 | Live RTP | Kết quả |
|---|---|---|---|---|---|---|---|
| | | | | | | | Chờ thiết bị |

### ATEM hai chiều liên tục

Bản 4.2.0 có AtemSync và hai tùy chọn AtemZoomFeedback, AtemFocusFeedback. Trong **ATEM Link**, chọn **ATEM ↔ camera · hai chiều liên tục** cho mọi loại camera đã gán CAM. Ứng dụng giữ một phiên UDP 9910 bằng atem-link.cjs.

1. Chọn card, nhập IPv4 switcher và input vật lý. Chọn đường điều khiển camera: Blackmagic REST, Panasonic AW, Canon XC, VISCA 52381/1259 hoặc Middle Control TCP. Chỉ trường có đơn vị tương ứng mới được đồng bộ (bảng trong `src/atem-sync.mjs`).
2. Bật đối chiếu rồi **Bật đồng bộ hai chiều liên tục**. Bảng hiển thị giá trị đọc được khi kết nối.
3. Xoay núm iris, focus, zoom hoặc đổi WB trên panel ATEM. Camera nhận giá trị mới nhất, không xếp hàng các giá trị cũ. Nhật ký ghi từng lần chuyển.
4. Gửi giá trị từ cột **Gửi từ camera**. Sau khi camera chấp nhận, ứng dụng ghi lại vào ATEM. Zoom và focus chỉ ghi khi bật phản hồi tương ứng. Giá trị ATEM trả về trong 1,5 giây được lọc để tránh vòng lặp.
5. Ngắt switcher: phải thấy thông báo mất liên kết. Đổi CAM hoặc gán lại camera: phiên dừng. Bật lại để đọc trạng thái mới.

| Switcher · firmware | Input | Camera · đường | ATEM → camera | Camera → ATEM | Mất kết nối | Kết quả |
|---|---|---|---|---|---|---|
| | | | | | | Chờ thiết bị |

### Zoom Loop và Camera Shake trên camera IP

Lưu cue Zoom Loop hoặc Camera Shake trong Automations của CAM đã gán camera IP. Panel IP hiện dưới cue. Chọn đường điều khiển, card và đối chiếu.

| Đường | Zoom Loop | Camera Shake |
|---|---|---|
| VISCA 52381/1259 | Zoom tuyệt đối 0 ↔ 16384 | Bước pan/tilt theo biên độ, Stop khi dừng |
| Panasonic AW, Canon XC, Blackmagic REST | Zoom 0 ↔ 100% | AW bước 16, XC bước 100. Blackmagic không có Shake |
| Tail 2 REST | Zoom 1,0× ↔ 5,0× | Không hỗ trợ |
| Sony SDK | Jog zoom Savonar, gửi 0 sau mỗi vòng | Không hỗ trợ |
| Middle Control TCP | Bước zoom 150 ms lặp trong thời gian vòng | Pan, tilt, roll, zoom theo APC-R của CAM, Stop khi dừng |

Mỗi lệnh chờ phản hồi trước khi gửi lệnh tiếp. Stop, mất tiêu điểm hoặc đóng panel kết thúc vòng, đợi lệnh đang chờ rồi gửi lệnh dừng nếu đường có. Ghi thời gian thực tế của một vòng, biên độ và vị trí sau khi dừng.

### Firmware APC-R và Middle Updater

Theo ApcrFirmwareReference của bản 4.2.0: phiên bản tham chiếu mặc định 2.0.5, chỉ mục JSON tải từ giao diện, lưu đệm kèm thời điểm tải và so sánh với phiên bản thiết bị.

1. Bấm **Đối chiếu firmware APC-R**. Ứng dụng đọc phiên bản qua REST và UDP rồi báo **Có firmware mới hơn**, **Đang dùng bản mới nhất** hoặc **Chưa đủ chi tiết** khi máy chỉ trả 2 phần (ví dụ 2.0).
2. Nếu có URL chỉ mục HTTPS do hãng cung cấp, nhập vào ô **Chỉ mục firmware** và bấm **Cập nhật chỉ mục**. Hỗ trợ danh sách phiên bản, releases/tag_name và trường latest. Chỉ nhận phiên bản ba phần.
3. **Nạp firmware bằng Middle Updater**: xác nhận để dừng mọi phiên APC-R V2 và mở Middle Updater đã cài. Làm tiếp theo [F06](./F06-Middle-Updater.md). Ứng dụng không tự ghi firmware.

## Panel điều khiển sáu nhóm

1. Gán camera hoặc APC-R vào CAM trong Controllers. Đọc thông tin máy, lưu thông số ban đầu và đối chiếu serial. Dùng thiết bị không phát sóng và để trống vùng chuyển động.
2. Mở Camera, Motion, Presets hoặc Record Center (Pro). Chọn đường điều khiển cho từng panel. Với kết nối trực tiếp, bấm **Đọc card mạng**, chọn card cùng mạng và xác nhận IP. Mật khẩu dùng một lần. Chỉ dùng HTTP trên LAN tin cậy.
3. Thử từng lệnh, kiểm tra máy và khôi phục thông số. Nếu mất phản hồi, kiểm tra máy trước khi gửi lại. Trạng thái đã gửi hoặc phản hồi chung chưa xác nhận thay đổi. Lưu preset sẽ ghi đè, chỉ thử với ô trống. Record Center gửi riêng tới CAM, độc lập với ghi nhóm.
4. Đổi CAM, đổi card, rút mạng và thử lại. Kiểm tra kết quả cũ biến mất, không phát lại lệnh và phải xác nhận lại trước khi điều khiển. Với thiết bị có serial ONVIF đã lưu, thử thay máy cùng IP để kiểm tra chặn ghi.

| Nhóm | Thử trực tiếp | Đối chiếu |
|---|---|---|
| Panasonic CX | [P2 TCP 49152](https://eww.pass.panasonic.co.jp/pro-av/support/content/guide/DEF/P2Protocol_and_Command.zip) với tài khoản máy | Bật và tắt AF, auto iris, shutter. Đối chiếu truy vấn sau ghi. Kiểm tra file ghi sau Start và Stop. |
| OBSBOT | [Tail 2 HTTP](https://github.com/lxman/obsbot-mcp/blob/main/TAIL2-PROTOCOL.md) hoặc VISCA | Thử AF, focus, zoom, Only Me và từng đầu ra. Kiểm tra ghi hình, preset 1–3 và khả năng nhận stream riêng. |
| AIDA | VISCA UDP 1259 hoặc 52381 | Đọc lại iris, gain, shutter, WB, focus, bù ngược sáng và zoom. Thử preset và [bước pan/tilt VISCA](https://docs.ptzoptics.com/resources/visca-api/movement/) nếu model hỗ trợ. |
| Telycam | VISCA hoặc Tracking Telycam qua HTTP 80 | Đọc trước và sau từng thay đổi. Thử bật tracking, chế độ, vị trí và tỷ lệ người, thời gian mất mục tiêu theo 0,1 s, bảng, khóa tilt, khóa zoom và giới hạn PT. Đối chiếu mã và phạm vi theo firmware. Trong Camera, chuyển sang VISCA và chọn lại card. Thử đổi mục tiêu trái/phải và hủy ghi trước khi xác nhận lưu giới hạn trên trái 251, dưới phải 253 hoặc vị trí 1 (255). Đối chiếu [bảng lệnh VISCA Telycam](https://images.prolighting.de/manuals/Telycam-VISCA-Commands-List-20250326.pdf#page=3). Vị trí 2 (254) có trên giao diện 4.2.0, chưa xác minh theo firmware. Không ghi đè ô đang dùng. Kiểm tra trực tiếp trên máy sau khi VISCA báo hoàn tất. |
| Sony | Sony SDK của bản 4.2.0 cài cục bộ | Thử AF, auto iris, auto gain, auto WB, auto shutter và khẩu. Kiểm tra Home trên FR7/BRC-AM7 và Start/Stop trên FX6. Mặc định mỗi lệnh dùng phiên riêng. Bật **Giữ phiên Sony sau lệnh**, gửi hai lệnh và xác nhận không phải nhập lại mật khẩu. Chỉ một panel có thể giữ phiên. Bỏ chọn trước khi chuyển panel. Thử đổi CAM, card hoặc giao thức, kiểm tra phiên cũ đóng. Rút mạng rồi cắm lại và kiểm tra lệnh cũ không tự chạy. |
| APC-R | Đọc LAN và CAN trong Controllers. Điều khiển trực tiếp qua V2 hoặc chọn API ứng dụng gốc | Thử theo dõi góc, quay từng trục, zoom, về giữa và ActiveTrack. Rút CAN khi LAN còn hoạt động. Kiểm tra telemetry mất, ngừng theo dõi và khóa lại lệnh. |

### Điều khiển qua Middle Control

Mở ứng dụng gốc riêng, kết nối đúng camera và gimbal trên cùng số CAM. Chọn TCP 11580 hoặc 11584 theo cấu hình và bấm **Đọc trạng thái**. [External SDK](https://www.middlethings.co/support/docs/joysticks-and-controllers/external-sdk-api/) nhắm theo số CAM. Luồng này không xác minh IP hay serial trong ứng dụng gốc. Preset thuộc CAM và có thể thay đổi cả camera lẫn gimbal. Từng lệnh phụ thuộc driver và firmware.

Trong Motion, bật **Theo dõi telemetry** để đọc lại sau mỗi 400 ms tính từ khi có phản hồi. Đối chiếu góc với máy. Thử đổi CAM giữa bước di chuyển và kiểm tra Stop về đúng CAM cũ. Ứng dụng gốc quản lý kết nối APC-R. Giao diện TCP không cho biết phiên bản telemetry. Không phân phối kèm runtime, SDK hay firmware của hãng.

### APC-R telemetry V2 trực tiếp

1. Trong Controllers, kiểm tra IP, serial và firmware rồi gán APC-R cho CAM cần thử. Đóng ứng dụng đang giữ UDP 11582, kể cả Middle Control gốc. Chỉ một phiên V2 dùng cổng này.
2. Trong Motion, chọn **APC-R · Motion và telemetry V2**, bấm **Đọc card mạng**, chọn card cùng mạng con rồi bật **Theo dõi telemetry V2**. Kiểm tra số thứ tự tăng, trạng thái CAN và BLE. Để trống ô xác nhận điều khiển khi chỉ đọc. Không tự đổi liên kết CAM.
3. Đối chiếu pan, tilt và roll với chỉ báo trên gimbal. Ghi cả giá trị thô và góc hiển thị. Bản này quy đổi theo 0,1° mỗi đơn vị. Zoom, focus, iris, pin và mã trạng thái giữ giá trị thiết bị trả về. Không suy ra CAN từ BLE.
4. Rút CAN trong khi giữ LAN. Nếu APC-R vẫn phát gói, số thứ tự tiếp tục tăng, CAN báo ngắt và panel ẩn góc cùng thông số ống kính. Kiểm tra tương tự khi thiết bị ngủ. Các nút vận tốc bị khóa khi không có CAN hoặc gimbal ngủ.
5. Ngắt mạng. Khi không có mẫu mới trong 250 ms, panel ẩn số đo. Sau 1,5 giây không có mẫu hợp lệ, panel báo lỗi và bỏ chọn theo dõi. Nối lại rồi bật thủ công. Đổi CAM, card hoặc đường điều khiển và kiểm tra phiên cũ dừng, cổng được giải phóng. Thử khi cổng đã bị chiếm.
6. Ghi kết quả vào biên bản bên dưới. Lưu mẫu đăng ký và phản hồi thật, phiên bản firmware, nhịp gói, độ dài payload và các trường khác với bảng dưới đây.

#### Định dạng suy ra từ Middle Control 4.2.0 trên Windows x64

Đã đối chiếu `MiddleControlEngine.Start`, `ApcrV2Link.SubKeepalive`, `HandleBinary`, `ApcrTelemetry` trong MiddleControl.Core và bộ mã hóa, giải mã trong MiddleControl.Runtime. SHA-256 của DLL runtime là `6F312995CA78824601CBB9A6C4F1F304230109D7418FFC1D3278E86C4515978D`. Mẫu dưới đây được tính từ mã, chưa thu trên phần cứng.

Khung UDP bắt đầu bằng `AC 71 01`. Tên liên kết là V2, byte phiên bản khung là `01`. Byte thứ tư là loại gói, kế tiếp là payload và CRC 16 bit little-endian ở cuối. CRC tính trên header và payload, khởi tạo `0x3AA3`, XOR từng byte, dịch phải 8 lần mỗi byte với đa thức phản chiếu `0xA001`, không XOR cuối.

- Gói đăng ký loại `01` là `AC 71 01 01 3E 2D 1E 30 13`. Hai byte `3E 2D` là cổng nhận 11582, `1E` yêu cầu 30 Hz. Gửi UDP đến IP APC-R cổng 2390 khoảng mỗi giây. Panel lấy mẫu mới nhất khoảng 100 ms một lần.
- Ví dụ gói telemetry loại `02` là `AC 71 01 02 FF FF 03 00 7B 00 D3 FF 0A 00 29 72`. Số thứ tự 65535, cả CAN và BLE bật, góc thô 123, −45, 10. Chấp nhận theo IP nguồn của thiết bị, kiểm tra CRC và loại khung. Bỏ gói lặp hoặc cũ, hỗ trợ quay vòng 16 bit. IP và CRC không xác thực danh tính phần cứng.

| Offset trong payload | Kiểu little-endian | Giá trị |
|---|---|---|
| 0, 2 | u16, u16 | Số thứ tự, cờ. Bit 0 là CAN, bit 1 là camera BLE |
| 4, 6, 8 | i16 × 3 | Pan, tilt, roll. Payload tối thiểu 10 byte |
| 10, 12, 14 | i16 × 3 | Zoom, focus, iris nếu đủ byte cho từng trường |
| 16, 17, 18, 19 | u8, u8, i8, u8 | Camera, pin, nhiệt độ °C, hệ thống. Bit 0 của hệ thống báo ngủ |
| 20–26 | u8 × 7 | Nếu byte 20 bằng 1, đọc giới hạn tilt, pan, roll theo cặp cực đại và độ lớn phía âm. Chặn trên lần lượt 155/90, 180/180, 30/30 |

### Điều khiển APC-R V2 trực tiếp

**Chuẩn bị.** Làm theo [bước mở telemetry](#apc-r-telemetry-v2-trực-tiếp). Thử ngoài giờ phát hình, dọn trống vùng chuyển động và chuẩn bị cách dừng tại thiết bị. Dùng LAN tin cậy. Đối chiếu CAM, IP và thiết bị trước khi đánh dấu **Đã đối chiếu APC-R và vùng chuyển động**. Phiên V2 không có xác thực serial trong từng gói.

1. Bắt đầu ở tốc độ thấp. Giữ ngắn từng nút Pan, Tilt, Roll và Zoom theo cả hai chiều, hoặc đặt tiêu điểm vào nút rồi giữ Space hay Enter. Ghi chiều thực tế và góc trước, sau. Thử phối hợp các trục bằng cảm ứng nếu có. Nhả nút cuối để dừng.
2. Kiểm tra **Dừng APC-R**, Esc, mất tiêu điểm, chuyển CAM, đổi card và đóng cửa sổ. Kiểm tra gimbal cũ dừng, CAM mới không chuyển động và không tự chạy lại. Nút Dừng chỉ gửi vận tốc 0, không cam kết hủy hiệu chỉnh hoặc tác vụ tự động đã nhận qua HTTP.
3. Thử mất CAN và mất phản hồi theo điều kiện an toàn của thiết bị. Rust kiểm tra mỗi khoảng 66 ms, bắt đầu dừng nếu quá 250 ms không có lệnh giữ mới hoặc telemetry hợp lệ. Dữ liệu CAN ngắt hoặc trạng thái ngủ cũng chặn vận tốc. Khi đứt đường truyền, gói Stop có thể không tới APC-R. Ghi thời gian tự dừng của firmware riêng.
4. Khi đã dừng, thử từng thao tác bên dưới. Bấm lần thứ hai để xác nhận hoặc chọn **Hủy**. Chỉ hiệu chỉnh khi thiết bị đã được chuẩn bị theo hướng dẫn của hãng. Đối chiếu kết quả tại thiết bị và trên telemetry. Không tự gửi lại POST khi mất phản hồi.

| Nút | POST trực tiếp tới IP APC-R, HTTP 80 |
|---|---|
| Về giữa | `/api/v1/ptz/recenter` |
| Đổi ActiveTrack | `/api/v1/ptz/track` |
| Hiệu chỉnh gimbal | `/api/v1/gimbal/calibrate` |
| Ngủ | `/api/v1/gimbal/sleep` |
| Đánh thức | `/api/v1/gimbal/wake` |
| Quét lại BLE | `/api/v1/system/ble/rescan` |

**Gói điều khiển.** Trong bản 4.2.0, `GimbalDriver` gọi `ApcrV2Link.SendVelocity` theo nhịp 66 ms. Gói UDP 2390 có 15 byte. Sau `AC 71 01 03` là mặt nạ `0F`, rồi bốn số i16 little-endian lần lượt là pan, tilt, roll, zoom và CRC cùng quy tắc với telemetry. Ba trục góc giới hạn ±2024, zoom ±2048. Panel chọn mặc định 20%, có thể chỉnh từ 8% đến 100%. Ba trục dùng tỷ lệ tuyến tính, zoom dùng lũy thừa ba. Đây là tỷ lệ lệnh, không phải tốc độ góc đo được.

- Mẫu tổng hợp cho vận tốc 128, −128, 1, −1024 là `AC 71 01 03 0F 80 00 80 FF 01 00 00 FC 47 E1`.
- Mẫu dừng là `AC 71 01 03 0F 00 00 00 00 00 00 00 00 45 E8`. Khi nhả, gửi gói đầu ngay và tiếp tục tới 15 gói nếu không có lần giữ mới. Khi hủy phiên, gửi ngay số gói còn lại trước khi đóng socket cũ.
- `ApcrV2Link.TryDiscrete` dùng `ApcrRestClient` cho sáu lệnh POST không có nội dung. Đặt tọa độ tuyệt đối và preset chung của CAM vẫn dùng đường API Middle Control đã có.

## Biên bản cho một lần thử

| Thông tin cần ghi | Giá trị |
|---|---|
| Ngày, người thử, phiên bản ứng dụng và SHA-256 của EXE | |
| Hãng, model, firmware, mã nhận dạng đối chiếu trên máy | |
| CAM, IP nguồn, UUID ONVIF nếu có | |
| Serial trên nhãn máy và kết quả đối chiếu thủ công | |
| Model, firmware và serial đọc qua ONVIF hoặc lỗi trả về | |
| Card mạng, IPv4 và tiền tố | |
| Giao thức, cổng, cách xác thực, tài liệu API | |
| Nếu qua ATEM, ghi model, firmware và số input của switcher | |
| Nguồn video, định dạng và kết quả kiểm tra độc lập | |
| Ảnh hoặc log đã loại bỏ thông tin đăng nhập | |

### Kiểm tra phát hiện và kết nối lại

1. Chọn card trong **Kiểm tra mạng IPv4**. Tìm hai lần, lưu một lần và thử nhập trùng IP. Ghi thời gian phản hồi, IP nguồn và UUID. Kiểm tra chỉ có một bản ghi.
2. Gán CAM, tắt camera rồi chọn **Kiểm tra lại ONVIF**. Mở lại ứng dụng và kiểm tra IP, UUID cùng CAM vẫn còn. Ghi nhận riêng việc không nhận được phản hồi và trạng thái kết nối điều khiển.
3. Bật lại camera. Chọn **Ghi serial camera** và lưu serial trên nhãn máy. Khi IP thay đổi, thử nhập sai serial rồi hủy. Kiểm tra IP, UUID và CAM cũ vẫn còn. Nhập đúng serial trên máy đích rồi xác nhận. Mở lại và kiểm tra IP mới, serial và CAM. Nếu IP cũ đã được dùng lại hoặc có UUID trùng, lưu bằng chứng xung đột. Không suy ra danh tính từ model hoặc UUID tự khai báo.
4. Sau khi lưu serial, thử cả **Kiểm tra lại ONVIF** và **Tìm camera ONVIF**. Kiểm tra ứng dụng tự đọc serial kể cả khi IP và UUID giữ nguyên. So sánh với nhãn máy và ghi kết quả. Khi IP đổi, kiểm tra nút **Đối chiếu camera** bị khóa trong lúc đọc và khi serial khác bản ghi. Bấm **Đọc serial ONVIF** để thử lại. Nếu camera yêu cầu đăng nhập, ghi lỗi và kiểm tra bản ghi không thay đổi. Nếu đã sai serial, kiểm tra nút vẫn khóa khi lần đọc lại gặp lỗi.

   Khi serial khớp, chọn **Đối chiếu camera**. Kiểm tra ứng dụng đọc lại đúng IP đích qua card đã chọn. Nhập đúng serial trên nhãn và kiểm tra **Xác nhận cập nhật** vẫn bị khóa trong lúc đọc, khi serial khác hoặc khi đọc lỗi. Bấm **Đọc serial ONVIF** để thử lại. Chỉ xác nhận khi cả hai serial khớp bản ghi. Mở lại và kiểm tra IP, UUID và CAM.

5. Đổi IP thủ công trên camera đã ghi serial. Chọn card cùng mạng con với IP mới rồi bấm **Lưu → Đọc serial ONVIF**. Ghi IP đích, model, firmware và serial trả về. Nếu serial khác nhãn đã lưu, kiểm tra **Xác nhận đổi IP** vẫn bị khóa kể cả khi nhập đúng serial cũ. Hủy và kiểm tra IP, UUID và CAM không đổi. Thử lại với đúng camera, nhập serial trên nhãn, xác nhận rồi mở lại để kiểm tra IP và CAM.

6. Mở lại camera, chọn card cùng mạng con và bấm **Đọc serial tại IP đã lưu** trước khi tìm kiếm. Ghi IP đích, model, firmware, serial và so sánh với nhãn máy. Nếu **Kiểm tra lại ONVIF** không tìm thấy camera, thử đọc trực tiếp lần nữa. Ghi riêng kết quả tìm kiếm và kết quả đọc. Kiểm tra IP, serial nhập tay và CAM vẫn giữ nguyên kể cả khi đọc lỗi hoặc serial khác.

7. Với camera đã ghi serial và đang gán CAM 3, chọn card rồi chọn CAM 4. Kiểm tra IP đích và card trong hộp xác nhận. Khi đang đọc, sai serial hoặc camera yêu cầu đăng nhập, nút **Thay camera** phải bị khóa. Bấm **Hủy** và kiểm tra cả hai CAM giữ nguyên. Thử lại với đúng thiết bị, đối chiếu serial trên nhãn rồi bấm **Thay camera**. Mở lại và kiểm tra CAM 4. Bỏ chọn card và thử gán ngoại tuyến để kiểm tra cảnh báo.

8. Chọn **Add this camera** rồi đổi card hoặc làm mới danh sách card trước khi lưu. Kiểm tra IP và UUID từ lần tìm cũ biến mất, còn IP nhập tay vẫn giữ khi đổi card. Tìm lại và lưu camera có UUID, chưa gán CAM và chưa ghi serial. Đổi IP thủ công, kiểm tra cảnh báo xóa UUID rồi hủy. Mở lại để kiểm tra IP và UUID cũ. Trên bản ghi thử, xác nhận đổi IP và kiểm tra UUID đã xóa, CAM vẫn chưa gán.

### Kiểm tra điều khiển

**F01.5 · Thử ngoài giờ phát hình.** Driver tham chiếu [danh sách lệnh VISCA của Sony](https://pro.sony/s3/2022/09/03065933/VISCA_Command_List_v4.pdf), gồm gói có header VISCA over IP, truy vấn phiên bản và bù sáng ngược. Camera chỉ nhận VISCA dạng raw hoặc cổng khác chưa được hỗ trợ.

1. Mở **Controllers → Cameras → Add by IP…**, nhập IP, chọn **Generic VISCA over IP** rồi **Add**. Chọn card cùng mạng con trong **Kiểm tra mạng IPv4**. Có thể thử trước khi gán CAM.
2. Bấm **Đọc VISCA**. Ghi mã hãng, model và ROM dạng hex, chụp giá trị ban đầu. Đối chiếu model và firmware trên máy. ROM là mã phiên bản trả về qua VISCA. Hai máy cùng model có thể trả về cùng bộ mã. Nếu đã ghi serial thủ công, thao tác ghi yêu cầu ONVIF đọc được serial khớp qua HTTP cổng 80.
3. Xác minh đúng camera và chế độ phơi sáng cho phép bù sáng ngược. Bấm **Bật** hoặc **Tắt bù sáng ngược**. Ghi giá trị đọc lại và kiểm tra trên máy. Bấm **Khôi phục bù sáng** ngay trong cùng cửa sổ rồi kiểm tra lần nữa. Mỗi lần bấm thay đổi hình ảnh thật. Ứng dụng chỉ nhớ giá trị đầu trong phiên mở thiết bị với card hiện tại.
4. Sau khi khôi phục, rút mạng và bấm **Đọc VISCA**. Kiểm tra thông báo lỗi và nút ghi biến mất. Cắm lại, kiểm tra đúng máy và đọc lại thủ công. Nếu mất phản hồi trong lúc ghi, kiểm tra trực tiếp trên máy và phục hồi theo giá trị đã chụp. Ứng dụng không tự phát lại lệnh.

Chỉ thử khi đã xác minh đúng thiết bị, giao thức và phạm vi giá trị. Ghi số đọc từ camera ở mỗi bước. Nếu không đọc lại được, đánh dấu bước đó chưa đạt.

| Thông số và đơn vị | Giới hạn | Trước thử | Giá trị gửi | Đọc lại | Đọc sau khôi phục | Bằng chứng |
|---|---|---|---|---|---|---|
| | | | | | | |

- Với PTZ, kiểm tra dừng khi nhả cần và đổi CAM. Khi mất mạng rồi kết nối lại, kiểm tra lệnh cũ không phát lại và phản hồi muộn không đổi CAM mới.
- Ghi kết quả tương ứng trên Camera, Motion, Presets, Joystick, ATEM Link, Automations, Record Center và Live/Multi View. Phân biệt lệnh gửi qua ATEM và lệnh gửi trực tiếp tới IP camera.
