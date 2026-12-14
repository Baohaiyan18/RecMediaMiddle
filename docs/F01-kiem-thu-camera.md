# F01 · Kiểm thử camera theo model và firmware

Chưa có kết quả từ thiết bị thật. Các dòng dưới đây dành cho lần thử đầu tiên. Ưu tiên máy VISCA có sẵn cho F01.5, tiếp theo là Canon CR-N và Panasonic AW khi có máy. Mã nhóm lấy từ [danh mục camera](../desktop/src/camera-types.json). Dòng F01.5 dùng loại Generic VISCA over IP do dự án bổ sung.

## Bảng kết quả

Mỗi tổ hợp model, firmware và đường điều khiển có một dòng riêng. Khi có máy, điền model cụ thể và phiên bản đọc trên máy, thay đường điều khiển bằng giao thức thực tế và liên kết tới biên bản. Giữ lại dòng cũ khi đổi firmware.

**—** chưa thử · **Đạt** có bằng chứng đúng model và firmware · **Lỗi** có bước tái hiện · **Không hỗ trợ** có tài liệu hoặc phản hồi xác nhận. Chỉ bật thao tác đã thử đạt. Ghi riêng kết quả video kể cả khi điều khiển được camera.

| Nhóm | Model | Firmware | Đường điều khiển | Kết nối | Đọc trạng thái | Iris | WB | PTZ | Preset | Ghi hình | Video | Biên bản |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| visca_ip (F01.5) | — | — | VISCA qua UDP 52381 | — | — | — | — | — | — | — | — | — |
| canon | — | — | Chưa xác định | — | — | — | — | — | — | — | — | — |
| canon-eos-r | — | — | Chưa xác định | — | — | — | — | — | — | — | — | — |
| panasonic-aw-cx | — | — | Chưa xác định | — | — | — | — | — | — | — | — | — |
| lumix | — | — | Chưa xác định | — | — | — | — | — | — | — | — | — |
| blackmagic | — | — | IP trực tiếp | — | — | — | — | — | — | — | — | — |
| blackmagic | — | — | Qua input ATEM | — | — | — | — | — | — | — | — | — |
| sony | — | — | Chưa xác định | — | — | — | — | — | — | — | — | — |
| sony-legacy | — | — | Chưa xác định | — | — | — | — | — | — | — | — | — |
| z-cam | — | — | Chưa xác định | — | — | — | — | — | — | — | — | — |
| ptzoptics | — | — | Chưa xác định | — | — | — | — | — | — | — | — | — |
| obsbot | — | — | Chưa xác định | — | — | — | — | — | — | — | — | — |
| birddog | — | — | Chưa xác định | — | — | — | — | — | — | — | — | — |
| aida | — | — | Chưa xác định | — | — | — | — | — | — | — | — | — |
| telycam | — | — | Chưa xác định | — | — | — | — | — | — | — | — | — |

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
