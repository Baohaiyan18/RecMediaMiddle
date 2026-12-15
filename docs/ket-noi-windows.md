# Kết nối thử trên Windows · 12/12/2026

Các đường kết nối dưới đây đều cần thao tác bật. Chạy trên mạng lab riêng. CAMERA, APC-R, ATEM và Canon XC trong bản này vẫn là mô phỏng. Riêng HyperDeck TCP có thể bắt đầu hoặc dừng ghi trên thiết bị thật khi người vận hành kết nối.

## F03 và P05 · Gamepad Windows

1. Trong cửa sổ chính, nhấn nút trên tay cầm, bấm **Quét gamepad** và chọn thiết bị. Trục và nút được đánh số từ 0. WebView2 lưu lựa chọn trục/nút theo chuỗi ID mà Gamepad API cung cấp. Hai tay cầm cùng ID dùng chung lựa chọn này.
2. Ở **Controller và gimbal**, chọn Gamepad và gán CAM, chế độ Master/Fixed, vùng chết, tâm, chiều và hành động nút. Bản này dùng chung một mapping logic cho Gamepad, hỗ trợ một tay cầm Windows hoạt động mỗi lần.
3. Thử giữ cần rồi đổi CAM ở chế độ Master, chuyển focus, rút/cắm lại và nhả cần. Cần về giữa và nhả nút trước khi nhận lần tiếp theo. WebView2 lấy mẫu 100 ms, Rust nhả quyền sau 500 ms không nhận mẫu chuyển động. Nếu đổi cổng hoặc index, hãy quét lại.

## P03 · VISCA over IP

Gán VISCA cho CAM, nhập IPv4 của NIC cùng cổng UDP và IPv4 nguồn của panel, bấm **Mở UDP**. Mặc định là 127.0.0.1:52381. Cổng 0 cho phép Windows chọn cổng trống. Trạm khóa vào IP và cổng nguồn đầu tiên gửi gói hợp lệ từ IP đã chọn. Đóng và mở lại nếu panel đổi cổng. **Ngắt VISCA** dừng điều khiển, **Đóng UDP** tắt listener.

Hỗ trợ khung VISCA over IP có header, sequence, ACK/completion, reset sequence, pan hoặc tilt một trục, zoom, tăng/giảm Blue Gain và Red Gain, hỏi vị trí và giá trị gain. Blue điều chỉnh WB, Red điều chỉnh Tint. Giá trị vị trí mô phỏng dùng 0,1 độ và zoom 0–1000. Cần kiểm lại thang đo theo model. Sau 800 ms không nhận lệnh chuyển động mới trên trục, trạm dừng trục và chờ lệnh nhả. Panel chỉ gửi một gói khi giữ cần sẽ bị dừng theo cơ chế này. Chưa có discovery ONVIF hay điều khiển camera vật lý.

## P07 · RTSP và SDI

- **RTSP** mặc định dùng MediaMTX trên máy. Để thử LAN, điền IPv4 riêng và cổng của relay đã cấu hình nhận publish, ví dụ 192.168.1.20:8554. Mở URI hiển thị bằng OBS qua TCP. Cấu hình mediamtx-local.yml vẫn chỉ nghe loopback. Bản này chưa có trường nhập tài khoản relay.
- **SDI** cần driver Blackmagic và bản FFmpeg có đầu ra DeckLink. Bấm **Liệt kê đầu ra SDI**, sao chép đúng tên thiết bị vào trường tên rồi **Đọc mode SDI**. Chọn một mode trùng với danh sách trước khi phát. Trạm hỗ trợ 1080p25, 1080p50 và 720p50, UYVY 4:2:2. Nguồn 640 × 360 ở 25 FPS được phóng lên, 50p có lặp khung. Cần đối chiếu hình ở đầu nhận. Khi không có thiết bị, thông báo từ FFmpeg có thể không phân biệt thiếu driver và thiếu hỗ trợ DeckLink.
- Hai đường này có hàng đợi và tiến trình FFmpeg riêng, cùng dùng lựa chọn theo Live View hoặc khóa CAM của Video Output. Khi mất hình, trạm phát khung đen.

## P08 · HyperDeck TCP

1. Trong **Record Center**, mở **Kết nối TCP** của HyperDeck A hoặc B. Nhập IPv4:cổng (thường 9993) và unique ID đã đối chiếu tại thiết bị. Bấm **Dùng thiết bị thật**. Kiểm tra slot, thời gian còn lại và trạng thái. Chỉ dùng media thử. Kiểm tra Arm đã lưu trước khi Start nhóm.
2. Mỗi lần thao tác mở kết nối mới, xác minh unique ID rồi gửi lệnh và đọc transport, slot. Nút **Đọc lại** cập nhật theo yêu cầu. Không có đăng ký sự kiện nền. Nếu mất phản hồi, đọc lại trước khi thao tác tiếp. Khi Stop nhóm còn thiết bị chưa xác nhận, kiểm trạng thái và bấm Stop nhóm lần nữa nếu cần.
3. Thử mất phản hồi trong lúc ghi, bỏ Arm trước Stop, đối chiếu clip trên từng deck. Đóng ứng dụng không dừng deck thật. Địa chỉ TCP chỉ áp dụng cho phiên ứng dụng hiện tại, phải gán lại sau khi khởi động. Hàng mô phỏng không phản ánh trạng thái của deck thật.

## Tài liệu giao thức

Đối chiếu [Sony VISCA Command List](https://pro.sony/s3/2022/09/03065933/VISCA_Command_List_v4.pdf), [FFmpeg DeckLink output](https://ffmpeg.org/ffmpeg-devices.html#decklink-1) và [Blackmagic HyperDeck Ethernet Protocol](https://documents.blackmagicdesign.com/DeveloperManuals/HyperDeckEthernetProtocol.pdf).
