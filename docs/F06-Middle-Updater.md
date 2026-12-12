# F06 · Bàn giao cập nhật APC-R bằng Middle Updater

Kỹ thuật viên thực hiện trong cửa sổ bảo trì của thiết bị. Dùng gói updater và firmware do nhà sản xuất cung cấp cho đúng model. Bản desktop đợt 0 chỉ có camera mô phỏng. Phép kiểm sau cập nhật cần ứng dụng điều khiển hỗ trợ APC-R thật.

| Thông tin của lần chạy | Ghi tại lab |
|---|---|
| Ngày, người thực hiện, mã ca | |
| Model và serial trên thiết bị | |
| Firmware hiện tại → firmware dự kiến | |
| Phiên bản Middle Updater, nguồn gói firmware | |
| CAM, NIC, địa chỉ APC-R, gimbal, mapping trục/tốc độ | |
| Bản sao cấu hình hoặc ảnh chụp trước cập nhật | |

1. Đối chiếu model/serial với thiết bị đã đặt lịch. Ghi lại cấu hình và kết quả một thao tác điều khiển có nhả cần trên đúng CAM. Đưa gimbal về trạng thái dừng và thoát Middle Control.
2. Nếu APC-R đang gắn trên gimbal, tắt gimbal. Chỉ nối một APC-R qua USB trong lần chạy. Mở Middle Updater, đối chiếu thiết bị được nhận diện, phiên bản hiện tại và firmware đích với biên bản. Nếu danh tính hoặc phiên bản đích chưa rõ, dừng trước thao tác ghi. [Hướng dẫn cập nhật của Middle Things](https://www.middlethings.co/support/docs/downloads/)
3. Thực hiện cập nhật theo chỉ dẫn của Updater. Giữ nguồn và USB trong lúc công cụ đang ghi. Lưu kết quả Updater và chờ thiết bị khởi động lại theo hướng dẫn của model. Nếu Updater báo lỗi, ghi nguyên văn lỗi và dùng quy trình khôi phục chính hãng cho đúng model.
4. Đọc lại serial và firmware. Thoát Updater, mở Middle Control, kiểm lần lượt kết nối LAN, liên kết gimbal và binding CAM. So mapping với bản ghi ban đầu.
5. Lặp thao tác điều khiển trên cùng CAM ở tốc độ thử đã ghi. Xác nhận chuyển động đúng trục và dừng khi nhả. Ghi kết quả từng phép kiểm cùng log/ảnh. Chỉ đánh dấu F06 đạt khi đủ bằng chứng trước và sau trên đúng serial.

| Firmware đọc lại | LAN/gimbal | CAM và mapping | Điều khiển/nhả | Log hoặc ảnh | Kết quả |
|---|---|---|---|---|---|
| | | | | | Chờ thiết bị |
