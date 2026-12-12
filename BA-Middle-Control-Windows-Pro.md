# Đặc tả nghiệp vụ và kỹ thuật · Middle Control trên Windows

**Mục tiêu:** từ nền Windows 4.2.0 Beta 6, giữ chín khả năng hiện có và bổ sung đủ chín nhóm Pro trong bảng so sánh của Middle Things. Kết quả mong muốn là một trạm Windows có thể vận hành từ lúc cấu hình giàn máy đến lúc ghi chương trình và xuất hình.

**Mốc đối chiếu:** 12/12/2026. Windows 4.2.0 là bản đã phân tích. macOS Pro là sản phẩm tham chiếu hành vi. “Windows mục tiêu” là yêu cầu của dự án. Chính sách giá, kích hoạt và giấy phép cho bản Windows mục tiêu chưa được quyết định. [So sánh chính thức](https://www.middlethings.co/support/docs/downloads/)

## 1. Ma trận phạm vi

| ID | Tính năng | Windows Free 4.2 | iOS Free | macOS Free | macOS Pro | Windows mục tiêu |
|---|---|:---:|:---:|:---:|:---:|---|
| F01 | Điều khiển camera qua Wi-Fi/Ethernet, hoặc Blackmagic qua ATEM SDI/HDMI | ✓ | ✓¹ | ✓ | ✓ | Kế thừa |
| F02 | Điều khiển gimbal qua APC-R/APC-R Mini | ✓ | ✓³ | ✓ | ✓ | Kế thừa |
| F03 | Gamepad | ✓ | ✓ | ✓ | ✓ | Kế thừa |
| F04 | Middle Remote và Remote Pro | ✓ | ✗ | ✓ | ✓ | Kế thừa |
| F05 | Tally từ ATEM | ✓ | ✗ | ✓ | ✓ | Kế thừa |
| F06 | Cập nhật firmware bằng Middle Updater | ✓ | ✗ | ✓ | ✓ | Kế thừa quy trình công cụ riêng |
| F07 | Bitfocus Companion | ✓ | ✗ | ✓ | ✓ | Kế thừa |
| F08 | Lưu và gọi preset | ✓ | ✓ | ✓ | ✓ | Kế thừa |
| F09 | Live View và OSD | ✓ | ✓ | ✓ | ✓ | Kế thừa |
| P01 | Multi View, 4 hoặc 9 ô | ✗ | ✓² | ✗ | ✓ | Bổ sung |
| P02 | ATEM Link cho camera tương thích | ✗ | ✗ | ✗ | ✓ | Bổ sung |
| P03 | Nhận điều khiển từ bàn VISCA over IP | ✗ | ✗ | ✗ | ✓ | Bổ sung |
| P04 | Automations: Camera Shake, Zoom Loop, Preset Sequence | ✗ | ✗ | ✗ | ✓ | Bổ sung |
| P05 | Multi-Operator | ✗ | ✗ | ✗ | ✓ | Bổ sung |
| P06 | Replicate Settings | ✗ | ✗ | ✗ | ✓ | Bổ sung |
| P07 | Video Output tới màn hình/HDMI, UltraStudio và phần mềm sản xuất | ✗ | ✗ | ✗ | ✓ | Bổ sung đầu ra tương ứng trên Windows |
| P08 | Record Center cho camera, HyperDeck và recorder của ATEM | ✗ | ✗ | ✗ | ✓ | Bổ sung |
| P09 | Bàn Canon RC-IP300 và RC-IP1000 | ✗ | ✗ | ✗ | ✓ | Bổ sung cả hai model |

¹ iOS điều khiển camera qua IP. ² iOS tối đa bốn ô. ³ iOS còn có thể nối trực tiếp gimbal DJI RS tương thích qua Bluetooth. Hình trong Live View/Multi View phụ thuộc camera và nguồn video qua LAN/Wi-Fi. Các dấu ✓ thể hiện hỗ trợ ở cấp sản phẩm; khả năng phơi sáng, PTZ, ghi và video phải tra theo model/firmware. [Ma trận nền tảng](https://www.middlethings.co/support/docs/downloads/) · [Tương thích thiết bị](https://www.middlethings.co/support/docs/compatibility/)

## 2. Mốc kỹ thuật đã xác minh trên Windows

Mẫu Inno Setup có SHA-256 `9001e1740a80f8659efa810bd80fa921f7db10b4d130de044ef13093190325d6`. Phân tích tĩnh xác định giao diện XAML, `MiddleControl.App.dll` và `MiddleControl.Core.dll` x64, runtime .NET 10, Flyleaf/FFmpeg và thành phần Direct3D. Năm kiểu nguồn hình trong lõi là RTSP, SRT listener, MJPEG qua HTTP, RTP qua UDP và JPEG polling. Dữ kiện này giúp chọn điểm tích hợp; việc sử dụng lại mã nguồn phụ thuộc quyền truy cập repository và SDK của đội triển khai. [Bằng chứng REA của mẫu](./Middle-Control-4.2.0-REA-evidence.json)

| Năng lực sẵn có | Dấu vết trong mẫu | Phần việc mới |
|---|---|---|
| Định tuyến và khả năng camera | Camera ID, CameraBindings, CameraCapabilities, CameraWriteRouter và driver theo hãng | Mang nguồn lệnh và ID đích xuyên suốt mỗi giao dịch. Kiểm tra khả năng từng đích khi điều khiển hàng loạt. |
| Hình và tally | LiveViewDescriptor, LiveViewWindow, AtemService, Flyleaf/FFmpeg | Quản lý nhiều phiên, ghép ô, chia sẻ frame cho đầu ra và cô lập lỗi từng nguồn. |
| Camera, gimbal, preset | CameraService, GimbalDriver, PresetService, đường telemetry APC-R | Bộ thực thi cue theo camera, quyền điều khiển theo trục và dừng chuyển động khi ngắt phiên. |
| Bàn điều khiển và tích hợp | MappingProfile, MpxSession, CommandParser, client VISCA, driver Canon XC | Adapter phía **nhận** lệnh của panel VISCA/Canon, gán thiết bị cho operator và phân phối feedback ngược. |
| Switcher và ghi | Blackmagic Switcher API, AtemService, IRecordingProvider, RecSnapshot | Liên kết shading giữa nhiều hãng, phiên cho nhiều switcher/HyperDeck, arm và tổng hợp kết quả ghi. |

## 3. BA cho phần kế thừa

| ID | Vai trò và user story | User flow | Điểm nghiệm thu hồi quy |
|---|---|---|---|
| F01 | Kỹ thuật viên cần đưa đúng camera lên bàn chỉnh hình. | Chọn mạng → scan/nhập IP → pairing nếu cần → gán Camera ID → đổi iris/WB. Với Blackmagic qua ATEM, chọn đúng đầu vào/ID trên switcher. | Đọc lại giá trị trên đúng máy. Kiểm tra một nhánh IP và một nhánh ATEM, cả trường hợp sai credentials hoặc camera offline. |
| F02 | Người quay cần điều khiển gimbal từ bàn. | Cấu hình mạng APC-R qua USB → xác nhận LAN và liên kết gimbal → chọn ID → pan/tilt → nhả cần. | Đúng trục, đúng gimbal, dừng khi nhả. Hiển thị được tình trạng APC-R online trong khi gimbal mất liên kết. |
| F03 | Operator muốn dùng controller quen thuộc. | Cắm/ghép gamepad → map trục, nút, deadband → lưu → kết nối lại. | Mapping đi theo thiết bị và thao tác đúng camera. |
| F04 | Người điều khiển muốn dùng Remote/Remote Pro. | Chọn Direct/Glue theo thiết bị → nhận diện → map → thao tác encoder/joystick. | Đúng ID, feedback nút/OLED phù hợp phần cứng. |
| F05 | Đạo diễn cần biết máy nào đang phát. | Kết nối ATEM → gán ID → chuyển Preview rồi Program. | Trạng thái tally tới đúng camera, độc lập với camera đang chọn trên UI. |
| F06 | Kỹ thuật viên cần nâng firmware APC-R. | Xác định đúng model/serial → đóng Middle Control → nối USB → Middle Updater thực hiện cập nhật → mở lại ứng dụng. | Đọc lại phiên bản thiết bị, xác nhận kết nối và cấu hình sau khi khởi động lại. |
| F07 | Người tích hợp muốn điều khiển từ Stream Deck qua Companion. | Companion mở TCP tới trạm → gửi hành động theo ID → nhận feedback. | Gọi đúng preset/REC trên đích và đọc trạng thái trở lại sau reconnect. |
| F08 | Đạo diễn muốn tái tạo góc máy đã lưu. | Chọn ID/slot → Save → đổi góc → chọn thành phần recall → Recall/Stop. | Chỉ các nhóm đã chọn được áp dụng trong giới hạn model. |
| F09 | Người kiểm hình muốn xem hình và OSD của một camera. | Mở Live View → chọn feed → bật công cụ nét/phơi sáng → ngắt và phục hồi video. | Phân biệt lỗi media với mất điều khiển. Các nút OSD không làm thay đổi thông số ghi ngoài thao tác người dùng chọn. |

## 4. BA cho chín use case Pro

| ID | User story và tiền điều kiện | Luồng chính | Kết quả và ngoại lệ nghiệp vụ |
|---|---|---|---|
| P01 | Là đạo diễn hình, tôi muốn so sánh nhiều camera mà vẫn biết máy nào đang lên sóng. Cần các ID đã gán. | Chọn layout 4/9 → gán nguồn → chọn nhãn → xem tally, REC và công cụ ảnh → gọi preset ngay tại ô. | Ô nhận lệnh xác định camera đích. Camera tắt video vẫn có ô trạng thái. Khi một feed hỏng, các ô còn lại tiếp tục. |
| P02 | Là người shading, tôi muốn chỉnh camera IP tương thích từ panel ATEM và thấy giá trị khi người khác chỉnh trên thân máy. Cần switcher và camera online. | Ghép input ATEM với ID → bật Link → đổi iris/WB trên panel → camera áp dụng → đọc lại → chỉnh từ camera và kiểm tra chiều về. | Hiển thị giá trị camera thực sự hỗ trợ. Sai ID, mất phiên và model generic VISCA chưa có profile phải hiện lý do. |
| P03 | Là operator PTZ, tôi muốn panel VISCA điều khiển cả camera/gimbal sau Middle Control. Cần panel trên mạng điều khiển. | Bật VISCA server → khai IP trạm trên panel → chọn ID bằng UI/Companion → pan/tilt/zoom và nhả cần → đọc phản hồi. | Panel nhìn thấy một đích mạng. Camera thực được xác định từ ngữ cảnh điều khiển. Màn hình panel có thể nhận hình qua P07 nếu tương thích. |
| P04 | Là người vận hành show, tôi muốn tự chạy cue riêng cho mỗi máy. Cần preset, zoom motor hoặc APC-R tùy loại cue. | Chọn camera → chọn Shake/Zoom Loop/Sequence → đặt tham số → Start từ UI/Companion → theo dõi → Stop. | Cue của hai ID chạy độc lập. Mất liên kết, người dùng Stop hoặc tiếp quản bằng tay phải kết thúc lịch gửi lệnh theo quy tắc mục 5. |
| P05 | Là trưởng nhóm camera, tôi muốn hai operator điều khiển hai camera cùng lúc. Cần ít nhất hai thiết bị đầu vào. | Bật Multi-Operator → đặt controller ở Master hoặc Fixed ID → gán A/B → vận hành đồng thời → đổi active camera trên UI. | Fixed ID giữ đúng máy. Đổi ID từ nút đã map trên một remote chỉ thay đích của remote đó. |
| P06 | Là kỹ thuật viên hình ảnh, tôi muốn lấy look của camera mẫu và áp cho nhiều máy trước giờ phát. | Đọc camera nguồn → chọn trường và camera đích → xem giá trị hợp lệ → áp dụng → đọc kết quả theo từng trường/đích. | Một máy thiếu iris hoặc chỉ hỗ trợ một số mức WB vẫn cho phép các đích khác hoàn tất. Hiển thị riêng giá trị yêu cầu và giá trị đã đọc lại. |
| P07 | Là kỹ thuật viên đầu ra, tôi muốn đưa hình đang giám sát tới màn hình trường quay, thiết bị SDI hoặc OBS trên Windows. | Chọn Live View hiện hành hoặc một ID cố định → chọn đầu ra và format → bật → kiểm tra hình ở đầu nhận. | Đổi active ID chỉ đổi nguồn ở chế độ theo Live View. Báo mất đầu ra riêng với lỗi camera. |
| P08 | Là người phụ trách ghi, tôi muốn thấy camera, ATEM và HyperDeck nào thực sự bắt đầu ghi sau một lần bấm. | Kết nối recorder → đọc media → arm các deck/switcher phụ → Start nhóm hoặc transport riêng → đọc trạng thái → Stop. | Thiết bị hết media hoặc offline hiện riêng. Thiết bị disarm vẫn điều khiển riêng được. Ghi một phần phải hiện rõ từng đích. |
| P09 | Là operator dùng Canon RC-IP300/1000, tôi muốn vận hành camera sau Middle Control như một camera đã đăng ký trên panel. | Bật endpoint XC → đăng ký từ panel qua discovery hoặc IP/cổng → chọn đích → dùng joystick, zoom, focus, exposure. | Cả hai model phải đăng ký và tái kết nối được. Đổi đích khi đang giữ cần phải đưa đích cũ về trạng thái dừng trước khi nhận chuyển động mới. |

## 5. Thiết kế Windows đề xuất và ca nghiệm thu

Các lựa chọn triển khai và điều kiện đạt dưới đây là yêu cầu mới cho Windows. Tài liệu tham chiếu ở từng mục mô tả sản phẩm Pro của hãng.

### P01 · Multi View

Dùng một phiên nhận/giải mã theo camera và profile hình để Live View, Multi View và Video Output có thể dùng chung frame khi cùng định dạng. Mỗi ô có nguồn, Camera ID, thời điểm frame cuối, trạng thái điều khiển và tally riêng. Bộ dựng hình hiển thị Camera ID/model/tên ATEM, viền Program/Preview và dấu camera đang được chọn. Scope, LUT và preset gắn với ô được thao tác. Ưu tiên frame mới khi một nguồn đến chậm để các ô khác tiếp tục cập nhật. [Hành vi Multi View](https://www.middlethings.co/support/docs/using-middle-control/live-view-multi-view/)

**AT-P01.** Chạy lần lượt bố cục 2×2 và 3×3. Ngắt feed ô 3, gọi preset trên ô 4 khi UI đang chọn máy 1. Đạt khi ô 3 báo mất hình, các ô còn lại cập nhật, chỉ máy 4 nhận preset. Ghi FPS theo ô, độ trễ, khung rơi, tải GPU và bộ nhớ trên cấu hình nghiệm thu.

### P02 · ATEM Link

Lưu liên kết giữa danh tính switcher/input và Camera ID. Dịch tham số shading qua bảng khả năng của driver, gồm đơn vị, bước, miền hợp lệ và quyền đọc/ghi. Mỗi thay đổi giữ nguồn phát, đích và giá trị đang chờ xác nhận. Khi camera lượng tử hóa giá trị, phát giá trị đọc lại một lần lên ATEM. Khi mất kết nối, đánh dấu dữ liệu cũ và đọc trạng thái mới trước khi mở lại đồng bộ. Dùng lại tally độc lập với cờ bật Link. [Phạm vi ATEM Link và giới hạn generic VISCA](https://www.middlethings.co/support/docs/using-middle-control/atem-link/)

**AT-P02.** Với camera IP có profile, chỉnh iris từ panel rồi WB từ camera. Hai phía hội tụ về giá trị camera chấp nhận và lưu lượng trở về mức nền khi ngừng chỉnh. Tắt Link rồi thử lại: tally tiếp tục cập nhật, shading ngừng truyền giữa hai phía.

### P03 · VISCA over IP Controllers

Bổ sung endpoint phía server trên NIC được chọn. Tham chiếu Pro dùng Sony VISCA qua UDP 52381; Windows hiện có chiều client gửi đi tới camera VISCA. Phân biệt peer là panel hay camera và kiểm tra xung đột bind. Chuẩn hóa thao tác liên tục, Stop, enquiry và feedback theo khả năng đích. Để tương thích panel, ánh xạ Blue Gain sang WB và Red Gain sang Tint. Phần tìm hình của panel dùng endpoint ONVIF công bố URI RTSP từ P07. [Thiết lập VISCA và ONVIF của hãng](https://www.middlethings.co/support/docs/joysticks-and-controllers/visca-over-ip/)

**AT-P03.** Panel thực điều khiển máy A, Companion chuyển sang B, sau đó thao tác mới chỉ tác động B. Thử giữ rồi nhả joystick, mất panel và trường hợp cổng bị chiếm. Với panel có màn hình, kiểm tra cả tìm dịch vụ lẫn hiển thị hình. Phần xem hình cần được nghiệm thu riêng với PTZ.

### P04 · Automations

Lưu cue theo camera. **Preset Sequence** có bảy bank, thứ tự slot, thời gian giữ và tốc độ chuyển. **Zoom Loop** có hướng đầu tiên, tốc độ, thời gian vòng tới 60 giây và thời gian nghỉ. **Camera Shake** có biên độ, tốc độ và các trục pan/tilt/roll/zoom, yêu cầu gimbal qua APC-R phù hợp. Đề xuất dùng đồng hồ đơn điệu, một lịch thực thi theo camera và cơ chế hủy lệnh đã xếp hàng. Stop ưu tiên hơn bước tiếp theo. Khi đứt mạng, ngừng lịch tại trạm; phát Stop và đọc lại trạng thái khi phục hồi nếu driver cho phép. [Các loại cue và tham số](https://www.middlethings.co/support/docs/using-middle-control/automations/)

**AT-P04.** Chạy sequence A và zoom loop B đồng thời, Stop A khi đang chuyển slot. B tiếp tục, A không chạy bước kế. Thử riêng biên độ/trục Shake trên gimbal và trường hợp camera thiếu APC-R. Ngắt rồi nối lại thiết bị giữa cue; phải cần thao tác Start mới để tiếp tục.

### P05 · Multi-Operator

Xác định đích tại thời điểm nhận input bằng danh tính controller, chế độ Master/Fixed và Camera ID. Theo dõi camera/trục đang chuyển động tới khi nhả cần hoặc mất controller. Lưu mapping qua reconnect. Quy tắc Windows đề xuất khi hai operator giữ cùng một trục: giữ quyền cho nguồn đang điều khiển đến khi nhả hoặc có thao tác tiếp quản rõ ràng, hiển thị nguồn đang giữ quyền. Fixed ID của gamepad/Middle Remote được ưu tiên nghiệm thu theo hành vi có tài liệu; panel mạng có cách chọn đích mô tả ở P03/P09. [Multi-Operator](https://www.middlethings.co/support/docs/joysticks-and-controllers/multi-operator/)

**AT-P05.** A pan máy 1, B zoom máy 2. Đổi camera trên UI, rút A rồi cắm lại. Máy 2 tiếp tục đúng hành động; mapping của A được khôi phục, máy 1 chỉ chuyển động lại khi có input mới. Thử riêng tranh quyền cùng trục và ghi rõ nguồn lệnh thắng.

### P06 · Replicate Settings

Chụp giá trị nguồn tại thời điểm xác nhận. Lưu trường, đơn vị và chế độ auto/manual cùng giá trị. Đối chiếu từng đích trước khi ghi. Giá trị rời rạc cần hiển thị phương án làm tròn để operator chọn; quy đổi ISO↔gain hoặc góc shutter↔thời gian cần dữ liệu hiệu chuẩn hoặc frame rate phù hợp. Tách kết quả từng trường thành đã xác nhận, bị bỏ qua, bị từ chối hoặc chưa xác nhận. Retry chỉ áp lại phần đã chọn. [Replicate Settings trên Camera Page](https://www.middlethings.co/support/docs/using-middle-control/camera/)

**AT-P06.** Nguồn đặt WB 5600 K, iris và shutter. Đích A hỗ trợ đủ, B khóa iris, C mất mạng giữa thao tác. Báo cáo phải chỉ đúng giá trị đọc lại ở A, lý do bỏ qua ở B và phần chưa xác nhận ở C. Sau khi C trở lại, retry C giữ nguyên kết quả A/B. Đồng nhất trị số giữa hai hãng vẫn cần operator kiểm hình để xác nhận look.

### P07 · Video Output

Chia sẻ frame từ nguồn Live View hoặc Camera ID đã khóa. Đề xuất ba đầu ra Windows: **màn hình/HDMI** qua display được chọn và chế độ toàn màn hình; **UltraStudio/SDI** qua Blackmagic Desktop Video SDK và thiết bị có khả năng playout; **OBS/phần mềm hoặc panel mạng** qua RTSP, với client được kiểm tra trên Windows. Syphon là cơ chế trên macOS. RTSP là lựa chọn tương đương về mục tiêu đưa hình vào phần mềm; độ trễ và khả năng tiêu thụ phải đo trên đường này. Thống nhất kích thước, tốc độ khung, pixel format và xử lý mất nguồn cho từng đầu ra. [Các đích Video Output của hãng](https://www.middlethings.co/support/docs/using-middle-control/middle-control-pro/) · [RTSP cho panel](https://www.middlethings.co/support/docs/joysticks-and-controllers/visca-over-ip/)

**AT-P07.** Nghiệm thu riêng trên màn hình HDMI thứ hai, màn SDI nối sau UltraStudio và OBS đang nhận RTSP. Dùng hình có chuyển động và số frame để kiểm tra đúng nguồn, tỉ lệ, mức màu, độ trễ và khung lặp. Thử đổi active camera ở cả hai chế độ nguồn, rút màn hình và ngắt RTSP client. Live View tại trạm vẫn vận hành.

### P08 · Record Center

Mỗi recorder có danh tính, trạng thái kết nối, trạng thái transport, khả năng media, thời điểm cập nhật và lựa chọn arm khi áp dụng. Gom bốn nhóm: master ATEM, switcher phụ có recorder, HyperDeck và camera. Hỗ trợ thêm HyperDeck qua scan hoặc IP, đọc bay/media, thời gian còn lại, file format và transport theo model. ATEM hiển thị đĩa, tên file và ISO record nếu model hỗ trợ. Hai chiều đồng bộ REC với master ATEM phải bật/tắt độc lập. Tách lệnh Start/Stop và đánh dấu nguồn sự kiện để tránh ghi lặp khi có feedback. Nếu mất mạng ngay sau Start, truy vấn transport trước khi retry. [Record Center và giới hạn media của ATEM](https://www.middlethings.co/support/docs/using-middle-control/camera/)

**AT-P08.** Arm một HyperDeck và một switcher phụ, disarm một deck khác, bật ghi camera. Bắt đầu từ UI rồi lặp ca bắt đầu từ master ATEM. Xác nhận nhóm armed và camera theo cấu hình thực sự ghi, deck disarm vẫn idle. Thử đầy đĩa và mất mạng sau Start. Dashboard phải hiện từng đích đã ghi, lỗi hoặc chưa xác nhận. Kiểm tra file/clip được tạo sau Stop trên thiết bị phù hợp.

### P09 · Canon RC-IP Controllers

Triển khai vai trò camera ảo phía panel. Sản phẩm tham chiếu quảng bá endpoint **Canon XC**, được panel nhận diện như **CR-N400**; có thể đăng ký thủ công bằng IP trạm và cổng **8085**. Bản Windows có driver phát lệnh XC tới camera thật; phần cần xây là discovery, đăng ký, phiên và phản hồi mà panel mong đợi từ một camera. Chuyển joystick, zoom rocker, focus và exposure tới driver/gimbal của ID đích. Tách danh tính endpoint ảo khỏi model thực để UI phản ánh đúng giới hạn thiết bị. [Canon RC-IP300/RC-IP1000](https://www.middlethings.co/support/docs/joysticks-and-controllers/canon-ptz-controllers/)

**AT-P09.** Thực hiện discovery, đăng ký IP thủ công, PTZ, nhả joystick, đổi focus/exposure và reconnect trên **từng** RC-IP300, RC-IP1000. Ghi model/firmware panel, ID đích và loại camera/gimbal. Chỉ công bố tương thích model sau khi có kết quả trên panel đó.

## 6. Luồng mạng và hợp đồng dữ liệu

| Luồng | Hướng nhìn từ Windows | Địa chỉ/cổng hoặc giao diện | Trạng thái bằng chứng |
|---|---|---|---|
| Companion và Glue | Nhận TCP từ client | 11580 và 11581 | Có trong mã Windows và tài liệu hãng. |
| External API | Listener xuất hiện trong mã khởi động | TCP 11584 | Tài liệu hãng dành API này cho macOS. Việc bind và phục vụ mặc định trên Windows cần thử riêng. Các ca Windows dùng Companion qua 11580. |
| APC-R/discovery | Trao đổi mạng cục bộ | mDNS UDP 5353; engine còn dùng UDP 11582 | Dấu vết tĩnh Windows. Chưa gán toàn bộ frame APC-R cho một cổng. |
| Camera VISCA / panel VISCA | Gửi tới camera / nhận từ panel | UDP 52381 mặc định | Chiều camera có trên Windows. Chiều panel là yêu cầu P03. |
| Panel tìm nguồn hình | Nhận truy vấn ONVIF; phục vụ RTSP | Dịch vụ ONVIF tham chiếu 11585, có thể chọn cổng rảnh tới 11594. URI tham chiếu RTSP dùng 8554, đường dẫn /live. | Tham chiếu macOS Pro. UI Windows phải cho xem cổng thực và NIC đang dùng. Cổng media thực phụ thuộc transport thương lượng. |
| Panel Canon | Nhận từ panel | Endpoint XC, đăng ký thủ công 8085 | Mốc tham chiếu Pro cho P09. Chi tiết discovery và vòng đời phiên cần xác minh với từng panel. |
| ATEM và HyperDeck | Kết nối tới recorder/switcher, nhận sự kiện | Blackmagic Switcher API và giao thức điều khiển HyperDeck theo firmware | Có đường ATEM nền trên Windows. Adapter recorder, discovery và cổng thực của từng thiết bị phải đối chiếu SDK/firmware và capture khi tích hợp. |
| Hình trên Windows | Nhận từ camera, xuất theo đích | Các transport nguồn ở mục 2; HDMI/SDI là đường video vật lý; RTSP là đường xuất IP | Không thể suy từ một cổng điều khiển sang dải cổng media cho cả hệ thống. |

Nguồn cho các cổng tham chiếu: [External SDK & API](https://www.middlethings.co/support/docs/joysticks-and-controllers/external-sdk-api/) · [VISCA/ONVIF/RTSP](https://www.middlethings.co/support/docs/joysticks-and-controllers/visca-over-ip/) · [Canon XC cho panel](https://www.middlethings.co/support/docs/joysticks-and-controllers/canon-ptz-controllers/).

**Quy tắc dữ liệu đề xuất.** Tách danh tính thiết bị vật lý, Camera ID nghiệp vụ và endpoint IP. Một ID có thể ghép camera IP với gimbal qua APC-R. Mỗi lệnh ghi nhận nguồn, đích tại thời điểm phát, thao tác, thời điểm, phản hồi và giá trị đọc lại nếu thiết bị cung cấp. Ba trạng thái *online*, *có hình* và *đang ghi* cập nhật độc lập. Khi đổi địa chỉ do DHCP, đối chiếu lại danh tính trước khi tiếp tục một binding cũ.

## 7. User flow tích hợp từ đầu tới cuối

1. **Chuẩn bị.** Kỹ thuật viên nối hai camera và một APC-R, gán ID, kiểm tra iris/PTZ và video riêng theo F01–F09. Kết nối switcher, HyperDeck và hai panel. Mở Multi View, đối chiếu tên input và tally với monitor trường quay.
2. **Cân hình.** Người shading dùng P02 chỉnh camera mẫu, dùng P06 sao chép các trường đã chọn rồi so ảnh trên P01. Đích báo không hỗ trợ được ghi vào kết quả từng trường để chỉnh tay.
3. **Vận hành.** Gán gamepad A cố định cho camera 1, remote B cho camera 2 bằng P05. Chạy sequence P04 trên máy khác. Thử panel VISCA P03 và Canon P09 lần lượt trên đích đã chỉ định. Kiểm tra không đổi đích của operator khác.
4. **Phát và ghi.** Kỹ thuật viên xuất một Camera ID cố định qua P07, arm recorder theo P08, bắt đầu ghi và đối chiếu tally, video đầu ra, trạng thái ghi từng thiết bị. Khi cut sang camera khác, đầu ra cố định vẫn giữ nguồn.
5. **Phục hồi và kết thúc.** Làm mất riêng video một camera trong hệ thống thử, quan sát ô tương ứng và khả năng điều khiển. Khôi phục nguồn, dừng cue, dừng ghi, xác nhận kết quả trên từng recorder và đối chiếu clip thực.

## 8. Điều kiện bàn giao

| Hạng mục | Bằng chứng cần thu | Điều kiện kết luận |
|---|---|---|
| Hồi quy Free | Kết quả F01–F09 trên Windows, có ca với cấu hình lưu từ 4.2.0 | Thiết bị và mapping cũ vận hành sau nâng cấp; cờ Pro tắt vẫn dùng được các luồng nền. |
| Bao phủ Pro | Biên bản AT-P01 đến AT-P09, model/firmware, phiên bản driver/SDK, cấu hình mạng, kết quả thực tế và lỗi còn mở | Từng ID có kết quả đạt hoặc giới hạn đã nêu rõ. Demo bằng mô phỏng được ghi riêng với kết quả trên phần cứng. |
| Hiệu năng | Đo 4 và 9 nguồn trong lúc xuất hình, điều khiển hai máy và nhận sự kiện REC; ghi độ trễ điều khiển p95, FPS, frame drop, CPU/GPU/VRAM | Trước khi chốt đạt, thống nhất máy Windows tham chiếu, loại nguồn, độ phân giải/FPS, thời lượng chạy và ngưỡng chấp nhận. Hiện chưa có số đo hoặc SLA đã duyệt. |
| Khả năng phục hồi | Nhật ký rút/cắm controller, mất một feed, mất switcher, recorder đầy, cổng đã bị chiếm, khởi động lại app | Không phát nhầm lệnh sang ID khác. Không tự chạy lại cue cũ. UI biểu thị trạng thái chưa biết tới khi có phản hồi. |
| Tương thích đầu ra | Mẫu UltraStudio, phiên bản Desktop Video, EDID/mode HDMI, OBS và thông số RTSP thực dùng | Có hình xác nhận tại đầu nhận của từng tuyến P07; công bố mode thực sự đã thử. |

**Trạng thái tài liệu:** đủ phạm vi BA cho 18 dòng của ma trận và đủ ca nghiệm thu cho chín phần mở rộng Pro. Chưa có bản Windows triển khai các yêu cầu mới, capture phiên Pro hay kết quả lab trong phạm vi tài liệu. Các điểm phải chốt trước khi phát hành là profile thiết bị/firmware, cấu hình và ngưỡng hiệu năng, cùng lựa chọn đầu ra cho phần mềm Windows.

## 9. Bố cục và ngôn ngữ thiết kế

**Bài toán đọc màn hình.** Trong một lần nhìn, operator cần biết đang điều khiển camera nào, camera nào đang lên sóng, máy nào đang ghi và lệnh vừa gửi đã có phản hồi chưa. Camera 2 có thể đang được chọn, camera 1 đang lên Program, còn cả hai cùng ghi. Giao diện phải biểu diễn đồng thời các sự kiện này.

Mục 9.1–9.3 ghi lại các chi tiết đọc được từ tài nguyên của bộ cài ở mục 2. Các số đo XAML là đơn vị hiển thị độc lập mật độ (DIP); cỡ chữ là giá trị FontSize trong XAML. Logo được kiểm tra trực tiếp ở kích thước 256 × 256. Vị trí khi Windows thay đổi DPI, hành vi focus thực tế và hình ảnh các trang dựng động vẫn cần kiểm tra trên ứng dụng đang chạy. Mục 9.4–9.6 là thiết kế và tiêu chí nghiệm thu đề xuất cho Windows mục tiêu.

### 9.1. Cấu trúc cửa sổ và bố cục hiện có

| Bề mặt | Quan sát từ XAML | Ý nghĩa khi mở rộng |
|---|---|---|
| Cửa sổ chính · `MainWindow.xaml` | Thanh tiêu đề cao 40. Bên dưới là NavigationView trái, rộng 260 khi mở. Nhóm Control gồm Overview, Camera, Motion, Presets. Tiếp theo là Controllers, APC-R devices, Cameras và Setup. Phiên bản nằm ở chân thanh điều hướng. Nội dung đổi trong một Frame. | Các trang vận hành toàn hệ thống có chỗ trong Control. Cấu hình riêng của một camera, remote hay controller nên mở từ chính thiết bị đó. |
| Cảnh báo toàn ứng dụng · `MainWindow.xaml` | Các InfoBar cần xử lý xếp ở đầu vùng nội dung, có nút như “Open camera settings”. Thông báo thông tin có vị trí riêng ở cạnh dưới. | Lỗi ảnh hưởng cả phiên vận hành dùng thanh có hành động. Lỗi của một camera hoặc recorder đặt tại chính ô/hàng bị ảnh hưởng. |
| Overview · `OverviewPage.xaml` | Thẻ thiết bị 212 × 216, padding 16, bo 12, viền cơ sở 1. Ảnh sản phẩm cao tối đa 86, có glyph dự phòng. Nguồn/pin ở góc trên trái, chấm REC phía phải. Dưới ảnh lần lượt là kết nối, tên, loại máy và dòng CAM/IP. Cả thẻ là một Button. | Danh tính vật lý và ID điều khiển cùng xuất hiện. Có thể dùng lại thứ tự đọc này trong thẻ recorder hoặc chọn nguồn video. |
| Camera, Motion, Presets · các file Page cùng tên; Motion dùng `GimbalPage.xaml` | Cả ba căn giữa vùng 744 có padding 24. Camera có hàng chia cột 4:3. Motion gom cụm hướng, khóa trục và thanh tốc độ. Presets tổ chức các slot có kích thước đồng đều. | Chiều rộng 744 phù hợp tác vụ chỉnh từng camera. Bảng nhiều recorder và lưới chín nguồn cần vùng nội dung co giãn theo cửa sổ. |
| Preferences · `PreferencesPage.xaml` | Vùng giữa rộng tối đa 760, padding 28, cấu hình ATEM dùng cột nhãn 170 và các nút thao tác cạnh trường nhập. | Cấu hình NIC, panel và đầu ra dùng mẫu nhãn–giá trị–hành động. Đặt kết quả thử kết nối sát cấu hình vừa thử. |
| Live View · `LiveViewWindow.xaml` | Cửa sổ hình riêng. Thanh trên có nhận diện camera, refresh, nguồn/pin, REC; thanh công cụ ở trái, dải chọn ở giữa cạnh dưới, cụm điều khiển ở góc phải dưới. Các trạng thái mất tín hiệu, reconnect và camera ngủ có nội dung riêng. | Hình là bề mặt chính. Công cụ thường dùng nằm sát biên; bảng thiết lập chuyên sâu mở tạm trên hình. Trong Multi View chỉ giữ các điều khiển cần đọc hoặc dùng tại ô. |

### 9.2. Màu, chữ, bề mặt và chuyển trạng thái

| Thành phần | Giá trị quan sát | Cách áp dụng |
|---|---|---|
| Accent | `SystemAccentColor` và `PanelAccentBrush` dùng xanh dương **#3B82F6**. Bảng accent có mức sáng #5C97F8 và các mức tối #2F68C5, #234E94, #183463. | Dùng cho lựa chọn và tương tác. Màu icon tùy chọn của một thiết bị phải giữ ý nghĩa nhận diện riêng với màu tally. |
| Bảng nổi trên hình | `PanelFlyoutPresenter` có nền **#F71E1E21**, viền **#26FFFFFF**, đường phân cách **#1AFFFFFF**, bo 12, viền 1, rộng tối đa 640, theme Dark. Mã tám chữ số trong XAML theo thứ tự **AARRGGBB**. | Bảng cài đặt OSD dùng chung nền và phân cấp chữ để đọc được trên cả cảnh sáng lẫn tối. Thẻ trang thường dùng brush theo theme của WinUI. |
| Chữ và số | Tiêu đề Camera/Motion 24 SemiBold. Trên thẻ Overview, tên 15 SemiBold, loại/trạng thái 12, CAM/IP 11; IP dùng Consolas. Một số trường số của Live View dùng Cascadia Mono, Consolas. Text chính/phụ/caption của panel lần lượt là #E8E8EA, #9A9AA0, #8A8A90. | Giữ tên camera và trạng thái ở cấp dễ đọc trước IP/metadata. Dùng chữ đơn cách cho timecode, bộ đếm và IP để các cột ổn định khi cập nhật. |
| Trạng thái tương tác | `CompactSwitch` có track 34 × 18, núm 10, biến thể checked, hover, pressed, disabled, focus hệ thống và chuyển tiếp 120 ms. Có style riêng cho nút glyph, nút OSD và lựa chọn theo phân đoạn. | Giữ cách biểu diễn thống nhất giữa toggle trạng thái, lựa chọn một chế độ và nút gửi lệnh tức thời. Kích thước hình vẽ bên trong có thể nhỏ hơn vùng nhận thao tác. |
| Phản hồi nghiệp vụ | Overview ràng buộc viền thẻ với tally, dùng chấm REC **#FF3630**, đồng thời có chấm **và chữ** cho trạng thái kết nối. | Trên màn hình Pro, dùng viền/nhãn PGM hoặc PVW cho tally, chấm kèm REC cho ghi hình, nhãn CAM cho định tuyến. Trạng thái chờ xác nhận có chữ riêng. |

### 9.3. Hệ thống icon và tài sản đồ họa

**Biểu tượng ứng dụng.** `Assets/MiddleControl.ico` chứa sáu kích thước 16, 32, 48, 64, 128 và 256 px. Bản 256 px có nền vuông bo góc đen chuyển sắc với chữ M góc cạnh màu bạc ở giữa. Đây là dấu nhận diện khi tìm ứng dụng trong Windows. Trong màn hình vận hành, bộ cài dùng ảnh sản phẩm để nhận ra phần cứng và glyph đơn sắc để nhận biết hành động.

| Vị trí hoặc hành động | Tài nguyên quan sát | Quy tắc cho UI mở rộng |
|---|---|---|
| Điều hướng chính | Overview `U+E71D` (lưới), Camera `U+E722`, Motion `U+E7C2` (di chuyển), Presets `U+F272` (bia). Mỗi FontIcon đi cùng nhãn. | Dùng icon và nhãn ở mục điều hướng. Nếu Multi View cũng dùng hình lưới, chọn hình chia màn hình 2×2 kèm nhãn “Multi View” để phân biệt với danh mục thiết bị Overview. |
| Thiết lập | USB device `U+ECF0`, Joystick mapping `U+E7FC`, Preferences `U+E713`. Bánh răng còn mở tùy chọn REC trong Live View. | Giữ bánh răng cho cấu hình; tên truy cập hoặc tooltip phải nói rõ cấu hình của *đối tượng nào*. |
| Hành động tại chỗ | Live View dùng refresh `U+E72C`, cảnh báo `U+E7BA`; Motion dùng bốn mũi tên và khóa trục `U+E72E`. | Giữ cùng họ nét đơn sắc và cùng nghĩa cho cùng thao tác. Mã glyph phụ thuộc icon font và phải kiểm tra hiển thị trên Windows đích. |
| Danh tính thiết bị | Overview ưu tiên ảnh theo model, có glyph 40 khi thiếu ảnh. Bộ cài có ảnh camera, APC-R và ATEM. | Giữ tỷ lệ ảnh, có icon dự phòng theo loại và luôn hiện tên/ID. Với hai máy cùng model, CAM và tên vận hành giúp chọn đúng đích. |
| Icon phủ trên video | Icon nhận diện trên thanh trên cỡ 14, refresh 12, cảnh báo kết nối 18; nhiều nút đặt trên nền tối bán trong suốt. | Đánh giá độ rõ trên ảnh trắng, tối và nhiều chi tiết. Với lệnh có hậu quả như Stop cue/Stop REC, thêm tên tác vụ và đích thay vì chỉ hiện hình vuông Stop. |

### 9.4. Bố cục đề xuất cho chín tính năng Pro

Đường vào dùng lại tên trang tiếng Anh của ứng dụng để đội thiết kế đối chiếu. Tên icon dưới đây mô tả hình và ý nghĩa dự kiến; mã glyph mới sẽ được chọn sau khi thử ở kích thước thật.

| ID | Điểm vào và thứ tự đọc màn hình | Icon, thao tác chính và phản hồi |
|---|---|---|
| P01 Multi View | Mở cửa sổ giám sát từ Camera hoặc Control. Thanh trên chọn 4/9 ô và kiểu nhãn. Mỗi ô có CAM/tên, hình, tally, REC và tình trạng feed. Chọn preset ngay tại ô. | Icon chia màn hình. Ô active có dấu chọn hoặc nhãn riêng để viền đỏ/xanh vẫn dành cho Program/Preview. Ô mất hình giữ nguyên vị trí, tên và thao tác Refresh. |
| P02 ATEM Link | Trong Camera, cạnh Camera ID đặt hàng liên kết có tên switcher, input ↔ CAM và trạng thái. Bảng chi tiết cho chọn input và xem khả năng đồng bộ. | Icon hai mắt xích kèm “ATEM Link”. Phân biệt đã cấu hình, đang đồng bộ, mất kết nối. Generic VISCA chưa có profile thì hiện lý do ngay cạnh công tắc. |
| P03 VISCA Controllers | Preferences → Controllers. Nhóm cấu hình theo thứ tự NIC/IP, cổng lắng nghe, panel, camera đích. Đặt trạng thái ONVIF/RTSP ở hàng video riêng. | Icon bàn điều khiển với nhãn “VISCA panel”. Tách “Đang lắng nghe”, “Đã nhận lệnh” và “Có hình trên panel” thành thông tin độc lập; chỉ hiển thị kết quả ứng dụng quan sát được. |
| P04 Automations | Control → Automations. Phần đầu chọn CAM và loại cue; phần giữa là tham số theo loại. Sequence có bank và danh sách bước; khi chạy hiển thị bước hiện tại và thời gian nghỉ. | Icon vòng lặp, Play/Stop kèm chữ. Stop giữ vị trí khi cue đổi bước. Lỗi thiếu APC-R hoặc zoom motor giải thích ngay trên cue tương ứng. |
| P05 Multi-Operator | Trang chi tiết controller đặt lựa chọn Master/Fixed ID cạnh CAM đích. Bảng tổng hợp có các cột controller, operator nếu được đặt tên, đích và người đang giữ trục. | Icon controller kèm CAM cố định. Khi tranh cùng trục, hiện nguồn đang giữ và hành động tiếp quản. Đổi camera trên UI vẫn để nguyên nhãn đích của controller cố định. |
| P06 Replicate Settings | Camera → Replicate Settings. Giữ nguồn ở đầu panel. Bên dưới chọn đích và trường, sau đó xem bảng giá trị nguồn, giá trị áp dụng và lý do bỏ qua trước khi gửi. | Icon sao chép kèm tên thao tác. Sau Apply, thay vùng xem trước bằng kết quả từng máy/từng trường và nút thử lại cho phần chưa xác nhận. |
| P07 Video Output | Preferences → Video Output. Bố cục đọc từ nguồn → đích → format → trạng thái. Phân biệt “Theo Live View” với “Camera ID cố định”; cho xem tên màn hình, UltraStudio hoặc URI RTSP thực. | Icon màn hình có mũi tên ra. Hiển thị riêng trạng thái nhận frame và trạng thái xuất. Với đầu ra không có telemetry phía nhận, dùng “Đang xuất” và để operator kiểm tra trên màn hình ngoài. |
| P08 Record Center | Control → Record Center. Thanh trên có tác vụ ghi nhóm và bộ đếm kết quả; phía dưới nhóm theo master ATEM, switcher phụ, HyperDeck và camera. Mỗi hàng có tên, media, thời gian còn lại, arm khi áp dụng và transport. | Chấm tròn kèm REC khi xác nhận ghi. Arm là lựa chọn đích, có nhãn riêng. Ví dụ “2 đang ghi · 1 chưa xác nhận” dẫn tới hàng cần xử lý. Stop nhóm nêu rõ phạm vi. |
| P09 Canon RC-IP | Preferences → Controllers → Canon RC-IP. Hiện danh tính XC công bố, địa chỉ đăng ký, phiên panel và camera/gimbal đích. | Dùng cùng họ icon panel với P03, thêm nhãn “Canon XC”. Trình bày CR-N400 ảo và model thiết bị thật thành hai hàng để kỹ thuật viên điền đúng lúc đăng ký. |

### 9.5. Quy tắc thao tác và nội dung giao diện

- **Giữ đích trong tầm nhìn.** Tên hành động nhóm phải có số đích hoặc danh sách đích đã chọn. Khi gọi preset tại ô Multi View, tên truy cập thể hiện cả slot và CAM, ví dụ “Gọi preset 2 trên CAM 4”.
- **Tách trạng thái do người dùng chọn khỏi kết quả thiết bị.** “Đã arm”, “Đang gửi Start”, “Đang ghi” và “Chưa xác nhận” có cách đọc riêng. Khi thiết bị mất kết nối, ghi thời điểm cập nhật cuối nếu còn hiển thị giá trị cũ.
- **Dùng một vị trí cho một loại phản hồi.** Lỗi tại máy xuất hiện trong thẻ/hàng của máy. Sự cố chung như mất switcher có thanh thông báo chung kèm hành động. Dạng lỗi một phần kết hợp tổng số với kết quả chi tiết để operator biết máy nào cần can thiệp.
- **Bàn phím và khả năng đọc.** Mọi nút chỉ có icon cần tên truy cập và tooltip. Tab theo thứ tự nhìn; Enter/Space kích hoạt điều khiển phù hợp, Escape đóng flyout và trả focus về nút mở. Focus bàn phím, camera active và Program có ba dấu hiệu riêng. Dùng chữ/hình bổ sung cho màu.
- **Cửa sổ hẹp và DPI cao.** Ưu tiên Camera ID, trạng thái và Stop; đưa nhãn phụ hoặc công cụ ít dùng vào menu có tên. Camera ID và nút Stop phải còn đọc và thao tác được khi thu hẹp panel. Lưới giữ thứ tự ô qua reconnect để operator duy trì vị trí quan sát.

### 9.6. Nghiệm thu giao diện

| Mã | Tình huống thử | Điều kiện đạt |
|---|---|---|
| UI-01 | Mở Overview với hai camera cùng model, một máy thiếu ảnh và một máy offline. | Nhận diện đúng theo CAM/tên, icon dự phòng hiển thị, đọc được trạng thái bằng chữ. Click hoặc dùng bàn phím mở đúng thiết bị. |
| UI-02 | Ở lưới chín ô, CAM 1 lên Program, CAM 2 active, cả hai ghi; làm mất riêng video CAM 1. | Vẫn đọc độc lập được bốn thông tin: danh tính, lựa chọn, tally và REC. Chỉ ô CAM 1 báo mất hình. Thao tác preset tại CAM 2 giữ nguyên đích. |
| UI-03 | Chạy cue và thử điều khiển cùng trục từ hai controller. | Nhìn thấy camera, cue, nguồn đang giữ trục và trạng thái. Stop cue đúng máy vẫn có thể thao tác từ bàn phím. |
| UI-04 | Replicate một cấu hình có trường không hỗ trợ; bắt đầu ghi nhóm có recorder đầy đĩa. | Mỗi màn hình cho biết đích thành công, đích lỗi, lý do và phần có thể thử lại. REC chỉ hiện cho đích báo đang ghi. |
| UI-05 | Chạy ở Windows scale 100%, 150%, 200%; thu hẹp cửa sổ và thử với video gần trắng, gần đen. | CAM, tally, REC, lỗi, focus và Stop còn phân biệt được. Flyout nằm trong vùng thao tác hoặc cuộn tới được. Nút chỉ có glyph đọc được tên bằng trình đọc màn hình. |
| UI-06 | Đổi nguồn xuất hình, ngắt panel và mở lại flyout cấu hình bằng bàn phím. | Xác định được nguồn và đích của tuyến lỗi; xem được endpoint thực; đóng flyout trả focus đúng nơi. Trạm không hiển thị xác nhận tại bên nhận khi chưa có phản hồi. |

## 10. Wireframe của chín tính năng Pro

Các hình dưới đây là bản thiết kế mức khung cho Windows mục tiêu. Đường dẫn phía trên mỗi hình thể hiện vị trí trong thanh điều hướng ở mục 9.1. Khung vẽ tập trung vào vùng làm việc; riêng Multi View mở ở cửa sổ giám sát độc lập. Tên thiết bị, IP, giá trị đo và tình huống lỗi là dữ liệu minh họa.

**Cách đọc.** `[Nhãn]` là nút, `[Giá trị ▾]` là danh sách chọn, `[×]` là ô đã đánh dấu và `(•)` là lựa chọn duy nhất đang bật. PGM/PVW là tally từ switcher, ◇ ACTIVE là camera đang chọn, ● REC là thiết bị đã xác nhận ghi. Mỗi icon thao tác đi kèm nhãn. Các sơ đồ dùng ký tự đơn cách để có thể đọc ngay trong Markdown và bản in.

### WF-P01 · Multi View

**Điểm vào:** Control → Multi View · Cửa sổ giám sát độc lập.

```text
┌──────────────────────────────────────────────────────────────────────────┐
│ ▦  Multi View                          Bố cục [4 ▾]   Nhãn [CAM + tên ▾] │
├──────────────────────────────────────────────────────────────────────────┤
│ CAM 1 · Toàn cảnh     PGM  ● REC    │ CAM 2 · Cận cảnh     ◇ ACTIVE  PVW │
│                                     │                                    │
│         Hình CAM 1                  │          Hình CAM 2                │
│ [◎ Preset]  [Scope]                 │ [◎ Preset]  [Scope]                │
├──────────────────────────────────────────────────────────────────────────┤
│ CAM 3 · Sân khấu                    │ CAM 4 · Khán giả                   │
│ ! Mất tín hiệu hình                 │ Video tắt · Điều khiển online      │
│ [↻ Thử lại]                         │ [◎ Preset]                         │
├──────────────────────────────────────────────────────────────────────────┤
│ Ô CAM 4 › Preset   [1 Toàn]  [2 Hàng đầu]  [■ Dừng CAM 4]                │
└──────────────────────────────────────────────────────────────────────────┘
```

**Icon và trạng thái.** ▦ mở lưới, ◇ đánh dấu máy đang chọn, ◎ gọi preset của ô, ↻ nối lại feed.

**Luồng thao tác.** Chọn 4 hoặc 9 ô → gán nguồn và nhãn → mở ◎ ngay tại CAM 4 → chọn slot 2. CAM 4 nhận lệnh, CAM 2 vẫn active. Ở bố cục 3×3, mỗi hàng có ba ô với cùng thứ tự thông tin; thu gọn Scope và công cụ phụ vào menu của từng ô.

**Nhánh ngoại lệ.** CAM 3 mất hình vẫn giữ vị trí; chỉ ô này hiện nút thử lại. Ô CAM 4 chủ động tắt video nên vẫn có điều khiển và không báo lỗi.

**Đối chiếu nghiệm thu:** AT-P01 · UI-02, UI-05.

### WF-P02 · ATEM Link

**Điểm vào:** Camera → CAM 2 → ATEM Link · Panel cấu hình ngay cạnh Camera ID.

```text
┌──────────────────────────────────────────────────────────────────────────┐
│ Camera   [CAM 2 · Cận cảnh ▾]                       [↔ ATEM Link]        │
├──────────────────────────────────────────────────────────────────────────┤
│ Liên kết shading    [Bật]             Trạng thái: Đang đồng bộ           │
│ Switcher [ATEM chính ▾]   Input [2 ▾]   ↔   CAM 2 · Cận cảnh             │
├──────────────────────────────────────────────────────────────────────────┤
│ Tham số       Nguồn thay đổi         Giá trị yêu cầu     Camera đọc lại  │
│ Iris          Panel ATEM             f/4                 f/4             │
│ WB            Thân máy CAM 2         5600 K              5600 K          │
├──────────────────────────────────────────────────────────────────────────┤
│ Tally: PVW                                      [Ngắt liên kết]          │
└──────────────────────────────────────────────────────────────────────────┘
```

**Icon và trạng thái.** ↔ chỉ liên kết hai chiều. Tally và trạng thái đồng bộ có nhãn riêng.

**Luồng thao tác.** Chọn CAM 2 → chọn switcher/input 2 → bật Link → đổi iris từ panel và đọc giá trị trả về → chỉnh WB trên thân máy, kiểm tra chiều về ở panel.

**Nhánh ngoại lệ.** Nếu switcher mất kết nối, giữ binding, đánh dấu giá trị cũ và hiển thị lần cập nhật cuối. Với camera thiếu profile, khóa nút Bật và ghi lý do tại hàng liên kết.

**Đối chiếu nghiệm thu:** AT-P02 · UI-01, UI-06.

### WF-P03 · VISCA over IP Controllers

**Điểm vào:** Preferences → Controllers → VISCA panel · Trang cấu hình dịch vụ.

```text
┌──────────────────────────────────────────────────────────────────────────┐
│ ⌨  VISCA panel                             Dịch vụ [Bật]                 │
├──────────────────────────────────────────────────────────────────────────┤
│ Giao diện mạng [Ethernet trường quay ▾]    IP trạm 192.0.2.10            │
│ Cổng UDP       [52381]                     [Áp dụng]                     │
├──────────────────────────────────────────────────────────────────────────┤
│ Trạm: Đang lắng nghe       Panel: 192.0.2.31 · Đã nhận lệnh              │
│ Đích theo UI/Companion: CAM 2 · Cận cảnh                                 │
│ Lệnh gần nhất: Pan → Stop                   Đích: CAM 2                  │
├──────────────────────────────────────────────────────────────────────────┤
│ Hình trên panel    ONVIF: 11585    RTSP: Tắt    [↗ Video Output]         │
└──────────────────────────────────────────────────────────────────────────┘
```

**Icon và trạng thái.** ⌨ biểu thị bàn phần cứng; ↗ mở cấu hình xuất hình P07.

**Luồng thao tác.** Bật dịch vụ trên NIC đã chọn → đăng ký IP trạm trên panel → chọn CAM 2 trong UI → pan rồi nhả cần → đối chiếu lệnh Stop và chuyển động trên camera. Muốn xem hình trên panel, mở P07 để bật tuyến RTSP.

**Nhánh ngoại lệ.** Nếu bind thất bại, thay dòng “Đang lắng nghe” bằng “Cổng 52381 đang được dùng” và đưa focus về cấu hình. Khi chưa có lệnh từ panel, giữ trạng thái “Chờ lệnh đầu tiên”.

**Đối chiếu nghiệm thu:** AT-P03 · UI-05, UI-06.

### WF-P04 · Automations

**Điểm vào:** Control → Automations · Trang vận hành cue theo camera.

```text
┌──────────────────────────────────────────────────────────────────────────┐
│ ⟳  Automations     Camera [CAM 3 · Sân khấu ▾]                           │
├──────────────────────────────────────────────────────────────────────────┤
│ Loại cue     [Preset Sequence ▾]      Bank [2 / 7 ▾]                     │
├──────────────────────────────────────────────────────────────────────────┤
│ Thứ tự preset                       │ Tham số bank                       │
│ 1   Toàn sân khấu                   │ Thời gian giữ     [5 s]            │
│ 2   Bục phát biểu   ◀ bước này      │ Tốc độ chuyển     [Chậm ▾]         │
│ 3   Cận khách mời                   │ [↑ Lên]   [↓ Xuống]                │
├──────────────────────────────────────────────────────────────────────────┤
│ Đang chạy · CAM 3 · Bước 2/3 · Còn giữ 3 s                               │
│ [▶ Chạy CAM 3] (khóa khi chạy)                  [■ Dừng cue CAM 3]       │
└──────────────────────────────────────────────────────────────────────────┘
```

**Icon và trạng thái.** ⟳ là vòng lặp, ▶ chạy, ■ dừng cue, ↑/↓ đổi thứ tự bước khi chỉnh.

**Luồng thao tác.** Chọn camera và loại cue → cấu hình → chạy → theo dõi bước → dừng đúng CAM. Chọn Camera Shake thay phần bank bằng trục, biên độ, tốc độ; chọn Zoom Loop thay bằng hướng đầu, tốc độ, thời lượng và nghỉ.

**Nhánh ngoại lệ.** Thiếu APC-R khi chọn Shake hoặc thiếu zoom motor khi chọn Zoom Loop: ghi lý do cạnh nút Chạy. Khi mất liên kết, dừng lịch của CAM đó và yêu cầu Start mới sau khi kết nối lại.

**Đối chiếu nghiệm thu:** AT-P04 · UI-03, UI-05.

### WF-P05 · Multi-Operator

**Điểm vào:** Controllers → Multi-Operator → chi tiết controller · Danh sách và trình chỉnh binding.

```text
┌───────────────────────────────────────────────────────────────────────────┐
│ ⌨  Multi-Operator   [Bật]                     UI đang chọn: CAM 2         │
├───────────────────────────────────────────────────────────────────────────┤
│ Controller        Operator       Chế độ          Đích       Trục đang giữ │
│ Gamepad A         Lan            Fixed ID        CAM 1      Pan           │
│ Middle Remote B   Minh           Fixed ID        CAM 2      Zoom          │
│ Gamepad C         —              Master          CAM 2      —             │
├───────────────────────────────────────────────────────────────────────────┤
│ Chi tiết: Gamepad A   Chế độ [Fixed ID ▾]   Đích [CAM 1 ▾]   [Lưu]        │
├───────────────────────────────────────────────────────────────────────────┤
│ ! CAM 1 / Pan đang do Gamepad A giữ.            [Tiếp quản trục…]         │
└───────────────────────────────────────────────────────────────────────────┘
```

**Icon và trạng thái.** ⌨ là nguồn input, ▾ đổi chế độ/đích; cảnh báo ! gắn với camera và trục tranh quyền.

**Luồng thao tác.** Bật Multi-Operator → chọn Gamepad A → gán Fixed ID/CAM 1 → lưu → dùng B điều khiển CAM 2 cùng lúc. Chuyển active trên UI: hàng Master đổi đích, hai hàng Fixed giữ nguyên. Khi tiếp quản, hộp xác nhận ghi nguồn cũ, nguồn mới và trục.

**Nhánh ngoại lệ.** Rút A khi đang pan: hàng A báo mất kết nối, giải phóng trục theo chính sách dừng. Cắm lại khôi phục mapping, chỉ phát chuyển động sau input mới.

**Đối chiếu nghiệm thu:** AT-P05 · UI-03, UI-05.

### WF-P06 · Replicate Settings

**Điểm vào:** Camera → CAM 2 → Replicate Settings · Panel thao tác theo bước.

```text
┌──────────────────────────────────────────────────────────────────────────┐
│ ▣  Replicate Settings       Nguồn: CAM 2 · Cận cảnh                      │
├──────────────────────────────────────────────────────────────────────────┤
│ 1 Chọn                 2 Xem trước                 3 Kết quả             │
│ Trường [×] WB  [×] Iris      Đích [×] CAM 1  [×] CAM 3                   │
├──────────────────────────────────────────────────────────────────────────┤
│ XEM TRƯỚC        Nguồn           CAM 1               CAM 3               │
│ WB               5600 K          5600 K              5600 K              │
│ Iris             f/4             f/4                 Bỏ qua · lens khóa  │
│ [‹ Chỉnh lựa chọn]                             [Áp dụng cho 2 máy]       │
├──────────────────────────────────────────────────────────────────────────┤
│ SAU KHI GỬI · thay vùng xem trước                                        │
│ CAM 1   ✓ WB 5600 K, iris f/4 đã đọc lại                                 │
│ CAM 3   ? WB chưa xác nhận · Iris đã bỏ qua     [↻ Thử lại WB CAM 3]     │
└──────────────────────────────────────────────────────────────────────────┘
```

**Icon và trạng thái.** ▣ biểu thị sao chép, ✓ là giá trị đã xác nhận, ? là chưa có phản hồi.

**Luồng thao tác.** Chọn trường và đích → xem bảng ánh xạ → xác nhận phạm vi → gửi → đọc kết quả từng trường. Hai vùng XEM TRƯỚC và SAU KHI GỬI minh họa hai thời điểm liên tiếp trong cùng panel.

**Nhánh ngoại lệ.** Nếu CAM 3 mất mạng sau khi gửi, chỉ cho thử lại trường WB chưa xác nhận của CAM 3. Iris bị khóa giữ lý do bỏ qua; CAM 1 giữ kết quả đã đọc lại.

**Đối chiếu nghiệm thu:** AT-P06 · UI-04, UI-05.

### WF-P07 · Video Output

**Điểm vào:** Preferences → Video Output · Cấu hình và giám sát một tuyến xuất.

```text
┌──────────────────────────────────────────────────────────────────────────┐
│ ↗  Video Output                                                          │
├──────────────────────────────────────────────────────────────────────────┤
│ Nguồn                               │ Đích và format                     │
│ ( ) Theo Live View                  │ Loại [RTSP ▾]                      │
│ (•) Camera ID cố định               │ NIC  [Ethernet trường quay ▾]      │
│     [CAM 1 · Toàn cảnh ▾]           │ Mode [1080p25 ▾]                   │
├──────────────────────────────────────────────────────────────────────────┤
│ Địa chỉ nhận: rtsp://192.0.2.10:8554/live             [Sao chép URI]     │
├──────────────────────────────────────────────────────────────────────────┤
│ Nguồn: Đang nhận frame CAM 1     Đầu ra: Đang xuất RTSP                  │
│ [Áp dụng]                                        [■ Dừng xuất hình]      │
└──────────────────────────────────────────────────────────────────────────┘
```

**Icon và trạng thái.** ↗ là đưa hình ra ngoài, ■ dừng tuyến xuất; nút radio xác định nguồn đi theo UI hay khóa CAM.

**Luồng thao tác.** Chọn nguồn → chọn RTSP, HDMI hoặc UltraStudio → chọn mode được thiết bị hỗ trợ → bật xuất → kiểm hình tại OBS, màn HDMI hoặc monitor SDI. Chọn HDMI thay URI bằng tên display; chọn UltraStudio hiện thiết bị và mode playout.

**Nhánh ngoại lệ.** Nếu rút đầu ra, giữ trạng thái nguồn camera bên trái và báo lỗi tại đích. Nhãn “Đang xuất” mô tả phía trạm; xác nhận hình tại bên nhận là bước riêng.

**Đối chiếu nghiệm thu:** AT-P07 · UI-05, UI-06.

### WF-P08 · Record Center

**Điểm vào:** Control → Record Center · Dashboard ghi nhiều thiết bị.

```text
┌──────────────────────────────────────────────────────────────────────────┐
│ ●  Record Center        [● Ghi nhóm · 3 đích]   [■ Dừng nhóm · 3 đích]   │
├──────────────────────────────────────────────────────────────────────────┤
│ Kết quả gần nhất: 2 đang ghi · 1 lỗi                 [Xem hàng lỗi]      │
├──────────────────────────────────────────────────────────────────────────┤
│ Nhóm / thiết bị     Theo nhóm      Media       Còn lại     Transport     │
│ Master ATEM         Bật            Disk 1      01:12:00    ● REC         │
│ ATEM phụ            [ ] Arm        Disk 2      00:42:00    [Ghi riêng]   │
│ HyperDeck A         [×] Arm        Bay 1       00:00:00    ! Đầy đĩa     │
│ Camera · CAM 2      Bật            Slot A      00:58:00    ● REC         │
├──────────────────────────────────────────────────────────────────────────┤
│ Master ATEM › Đồng bộ REC     UI → ATEM [Bật]    ATEM → nhóm [Bật]       │
└──────────────────────────────────────────────────────────────────────────┘
```

**Icon và trạng thái.** ● REC là đang ghi đã xác nhận, [×] Arm là chọn tham gia, ■ là dừng ghi đúng nhóm.

**Luồng thao tác.** Arm HyperDeck A, chọn master và CAM 2 → Ghi nhóm → đọc phản hồi từng hàng → chọn Xem hàng lỗi → xử lý media → gửi Ghi riêng tới deck nếu operator quyết định bổ sung → Dừng nhóm và kiểm tra clip.

**Nhánh ngoại lệ.** Nếu mất phản hồi sau Start, hiện “Chưa xác nhận” ở hàng đích và truy vấn transport trước khi cho thử lại. ATEM phụ đang disarm vẫn có nút ghi riêng.

**Đối chiếu nghiệm thu:** AT-P08 · UI-04, UI-05.

### WF-P09 · Canon RC-IP Controllers

**Điểm vào:** Preferences → Controllers → Canon RC-IP · Đăng ký panel và định tuyến.

```text
┌──────────────────────────────────────────────────────────────────────────┐
│ ⌨  Canon XC                                  Endpoint [Bật]              │
├──────────────────────────────────────────────────────────────────────────┤
│ Danh tính panel sẽ đăng ký          │ Thiết bị nhận lệnh thực            │
│ Camera ảo: Canon CR-N400            │ Đích [CAM 2 · Cận cảnh ▾]          │
│ IP trạm: 192.0.2.10                 │ Model: Sony FX3 (ví dụ)            │
│ Cổng: 8085     [Sao chép]           │ Chuyển động: qua APC-R đã ghép     │
├──────────────────────────────────────────────────────────────────────────┤
│ Phiên panel     RC-IP300 · Đã kết nối       [Chi tiết phiên]             │
│ Lệnh gần nhất   Zoom → Stop                 Đích CAM 2                   │
├──────────────────────────────────────────────────────────────────────────┤
│ Đổi sang [CAM 3 ▾]                       [Áp dụng đích mới]              │
└──────────────────────────────────────────────────────────────────────────┘
```

**Icon và trạng thái.** ⌨ nhận diện panel, nhãn Canon XC phân biệt với VISCA. Hai cột tách danh tính XC công bố và định tuyến nội bộ.

**Luồng thao tác.** Bật endpoint → trên RC-IP300/RC-IP1000 tìm camera ảo hoặc nhập IP và 8085 → chọn CAM đích → thử các trục, focus và exposure → xem phiên cùng phản hồi thực. Khi đổi đích giữa lúc di chuyển, dừng đích cũ trước, chờ input mới cho đích mới.

**Nhánh ngoại lệ.** Nếu panel chưa đăng ký, hiện “Chờ panel” và vẫn cho sao chép địa chỉ. Nếu panel còn kết nối nhưng camera đích offline, giữ thông tin phiên và báo lỗi ở cột thiết bị đích.

**Đối chiếu nghiệm thu:** AT-P09 · UI-03, UI-06.

### Luồng liên màn hình trong một buổi quay

| Giai đoạn | Đường đi của operator | Dấu hiệu để chuyển bước |
|---|---|---|
| Chuẩn bị hình | P02 liên kết input → P06 sao chép look → P01 so ảnh | Iris/WB đọc lại theo máy, tally đúng input, camera cần quay có hình. |
| Chuẩn bị điều khiển | P05 gán gamepad/remote → P03 hoặc P09 đăng ký panel tương ứng → P04 thử cue | Mỗi nguồn phát lệnh đến đúng CAM; nhả cần hoặc dừng cue chỉ tác động đích đã chọn. |
| Phát và ghi | P01 chọn nguồn giám sát → P07 xuất tuyến cố định → P08 arm và ghi nhóm | Kiểm hình ở đầu nhận và kiểm REC từng recorder. Chuyển active trên P01 vẫn giữ nguồn khóa trên P07. |
