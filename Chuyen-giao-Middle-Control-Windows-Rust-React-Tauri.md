# Bàn giao kỹ thuật · Xây dựng lại Middle Control cho Windows

**Đối tượng sử dụng** — Đội phát triển desktop và đội kiểm thử. Stack đã chốt gồm Rust, React và Tauri. Tài liệu này đặc tả công việc triển khai và bằng chứng cần thu. Trạng thái hiện tại là thiết kế, chưa có kết quả build hay nghiệm thu ứng dụng mới.

**Căn cứ** — [BA Middle Control trên Windows](./BA-Middle-Control-Windows-Pro.md) quy định phạm vi F01–F09, P01–P09, các ca AT-P01–AT-P09, UI-01–UI-06 và wireframe WF-P01–WF-P09. [Hồ sơ phân tích bản 4.2.0](./Middle-Control-4.2.0-REA-evidence.json) mô tả bản Windows dùng XAML/.NET và các thành phần media. Các dấu vết trong bộ cài chỉ là căn cứ để nhận diện hành vi cần đối chiếu. Quyền và khả năng dùng lại từng thành phần còn mở.

## 1. Phân công giữa React, Tauri và Rust

Thiết kế dưới đây là đề xuất triển khai cho stack đã chọn. Một thao tác trên UI đi từ React qua một lệnh Tauri đến Rust. Rust xác định đích, kiểm tra quyền điều khiển và khả năng thiết bị, rồi giao cho adapter tương ứng. Phản hồi từ thiết bị đi ngược về React. Lệnh từ gamepad, Companion và panel cũng đi qua cùng bộ định tuyến trong Rust.

| Thành phần | Trách nhiệm của đội triển khai | Điểm kiểm tra khi tích hợp |
|---|---|---|
| React | Dựng Overview, Live View, các màn Pro và biểu mẫu theo mục 9–10 của BA. Hiển thị Camera ID, nguồn điều khiển, tally, REC và lỗi theo từng đích. | Đổi camera đang chọn trong khi một thao tác còn chờ. Kết quả phải về đúng camera đã nhận lệnh. Kiểm tra focus, thao tác Stop bằng bàn phím và các mức scale trong UI-05. |
| Tauri | Quản lý cửa sổ desktop và giao tiếp giữa React với Rust. Cung cấp lệnh đọc trạng thái, thay binding, điều khiển thiết bị và đăng ký nhận sự kiện. | Mở lại cửa sổ trong khi recorder đang chạy. UI lấy trạng thái hiện hành trước khi hiển thị kết quả và xử lý được sự kiện tới trong lúc tải. |
| Lõi Rust | Quản lý danh tính vật lý, Camera ID, endpoint, quyền điều khiển từng trục, lịch cue, khả năng đọc/ghi và kết quả từng thao tác. | Hai controller cùng hoạt động, một controller rút giữa lúc pan. Dừng đúng đích, giải phóng đúng trục và giữ phiên của controller còn lại. |
| Adapter thiết bị trong Rust | Chuyển lệnh nghiệp vụ sang giao thức hoặc SDK tương ứng cho camera, APC-R, ATEM, HyperDeck, controller và panel. Chuẩn hóa lỗi, mất phiên và giá trị đọc lại. | Mỗi adapter có ca kiểm tra độc lập. Đối chiếu vai trò client/server, NIC và cổng thực với bảng luồng mạng ở mục 6 của BA. |
| Media và đầu ra | Quản lý phiên nguồn, bộ giải mã và các đích hiển thị/xuất. Chia sẻ frame giữa Live View, Multi View và Video Output khi cùng nguồn/profile. React điều khiển bố cục và nhận trạng thái; cơ chế đưa hình vào cửa sổ Tauri cần thử trên Windows. | Ngắt một feed khi đang xuất nguồn khác. Ghi riêng tình trạng điều khiển, frame cuối và tình trạng đầu ra. Chọn thư viện, SDK và cách dựng hình sau thử nghiệm tích hợp. |

### Hợp đồng tại ranh giới React–Rust

| Dữ liệu | Nội dung tối thiểu đề xuất | Hành vi cần giữ |
|---|---|---|
| Lệnh điều khiển | Mã thao tác, nguồn phát, Camera ID hoặc danh sách đích, hành động và tham số | Chốt đích khi phát lệnh. Kiểm tra binding và khả năng của đích trước khi gửi. |
| Kết quả | Mã thao tác, đích, trường bị tác động, giá trị yêu cầu, trạng thái xác nhận, giá trị đọc lại và lý do lỗi nếu có | Phân biệt đã gửi, thiết bị đã xác nhận, bỏ qua, lỗi và chưa xác nhận. Khi mất phản hồi REC, đọc lại transport trước khi cho thử lại. |
| Trạng thái phiên | Danh tính thiết bị, Camera ID, phiên kết nối, thứ tự cập nhật, trạng thái điều khiển, media, tally và REC | Bỏ sự kiện cũ khi thay phiên. Khi địa chỉ IP đổi, xác minh lại danh tính trước khi khôi phục binding. |
| Cấu hình | Binding, profile, mapping, preset và phiên bản định dạng | Kiểm thử lưu/mở lại cấu hình mới. Dành ca kiểm thử riêng cho dữ liệu 4.2.0 theo mục 8 của BA; cách nhập hoặc chuyển đổi chờ mẫu thực. |

## 2. Các đợt triển khai và kiểm thử đề xuất

Thứ tự dưới đây nhóm tính năng theo phụ thuộc kỹ thuật để QA khoanh vùng lỗi. Ví dụ, kiểm tra tally cơ bản trước đồng bộ shading, kiểm tra Live View một nguồn trước khi ghép chín nguồn. Mỗi đợt có thể chạy phần mô phỏng khi chưa có thiết bị. Kết quả trên thiết bị thật được ghi riêng theo model và firmware.

| Đợt | Phạm vi bàn giao | Ca quyết định kết quả của đợt |
|---|---|---|
| 0 · Khung desktop | Build React, khởi động cửa sổ Tauri, gọi Rust và nhận phản hồi từ hai camera mô phỏng. | Build từ checkout sạch. Gửi lệnh tới A, chọn B trước khi A phản hồi. Chỉ A nhận kết quả. Ngắt A và kiểm tra UI vẫn điều khiển được B. |
| 1 · Điều khiển cơ bản | F01 kết nối camera IP/ATEM, F02 gimbal APC-R, F03 gamepad, F04 Remote/Remote Pro, F05 tally, F07 Companion, F08 preset. F06 bàn giao quy trình firmware bằng Middle Updater riêng. | Chạy từng dòng hồi quy ở mục 3 BA. Đọc lại iris đúng đích qua IP và ATEM; nhả cần dừng đúng gimbal; kết nối lại controller giữ mapping; chuyển Program/Preview đúng input; gọi preset qua Companion. Với F06, đối chiếu phiên bản trước/sau và kiểm tra lại kết nối. Chạy UI-01. |
| 2 · Nhận và ghép hình | F09 Live View/OSD, sau đó P01 Multi View. Đối chiếu nguồn RTSP, SRT listener, MJPEG/HTTP, RTP/UDP và JPEG polling theo mục 2 BA. | Chạy ca F09 với lỗi media riêng, rồi AT-P01 ở bố cục 4 và 9 ô. Ngắt hình ô 3, gọi preset ô 4 khi UI chọn máy 1. Ghi kết quả từng ô và chạy UI-02. |
| 3 · Nhiều nguồn điều khiển | P05 Multi-Operator trước P04 Automations; P03 nhận lệnh panel VISCA và P09 nhận lệnh panel Canon XC. | AT-P05 và AT-P04 kiểm tra tranh quyền, Stop, mất phiên và yêu cầu input/Start mới. AT-P03 kiểm tra hướng nhận lệnh từ panel. AT-P09 chạy độc lập trên RC-IP300 và RC-IP1000. Chạy UI-03; phần hiển thị hình trên panel của P03 chờ đầu ra P07 ở đợt 5. |
| 4 · Đồng bộ thông số | P02 ATEM Link và P06 Replicate Settings, dùng lại định tuyến và bảng khả năng camera ở đợt 1. | AT-P02 kiểm tra đồng bộ hai chiều, giá trị lượng tử hóa và tally khi tắt Link. AT-P06 kiểm tra đích đủ khả năng, đích khóa iris và đích mất mạng. Thử lại đúng trường chưa xác nhận. Chạy phần Replicate của UI-04. |
| 5 · Xuất hình và ghi | P07 Video Output và P08 Record Center. Hoàn tất ca xem hình trên panel của P03. | AT-P07 kiểm riêng HDMI, SDI qua UltraStudio và RTSP tại OBS, ở cả chế độ nguồn cố định và theo Live View. AT-P08 kiểm arm/disarm, Start từ UI/master ATEM, đầy media và mất phản hồi. Đối chiếu clip sau Stop. Hoàn tất UI-04 và UI-06. |
| 6 · Nghiệm thu tích hợp | Chạy đủ luồng chuẩn bị → cân hình → vận hành → phát/ghi → phục hồi ở mục 7 BA. Chạy lại hồi quy nền khi tắt Pro. | Chạy UI-05 tại 100%, 150%, 200%. Kiểm cấu hình 4.2.0 khi có mẫu. Đo hiệu năng với 4/9 nguồn, xuất hình, điều khiển hai máy và nhận REC đồng thời. Kết luận hiệu năng sau khi có cấu hình tham chiếu và ngưỡng được duyệt. |

## 3. Quy trình build và bàn giao cho QA

1. **Chuẩn bị checkout.** Đội phát triển bàn giao mã React, dự án Tauri/Rust, manifest, lockfile, danh mục công cụ Windows và danh mục SDK cần cho từng tính năng. Ghi phiên bản thực dùng cùng mã commit của bản giao. Repository hiện có tài liệu và bộ cài tham chiếu; lệnh build cụ thể sẽ được ghi theo dự án mới khi khởi tạo.
2. **Chạy bản phát triển.** Khởi chạy desktop qua Tauri với giao diện React và lõi Rust. Dùng ca đợt 0 để xác minh cả chiều gửi lệnh lẫn chiều nhận sự kiện. Chạy các ca adapter mô phỏng trước khi cắm thiết bị.
3. **Tạo bản giao Windows.** Build tài nguyên React, đóng gói chúng cùng ứng dụng Rust qua Tauri. Ghi lại lệnh build thực tế, phiên bản, kiến trúc đích, phụ thuộc WebView2/media/driver và cách cài các phụ thuộc đã chọn. Định dạng bộ cài và cách phân phối phụ thuộc còn chờ quyết định.
4. **Kiểm bản đã đóng gói.** Cài trên máy thử được ghi trong biên bản, mở ứng dụng độc lập với máy chủ phát triển, kiểm tra UI tải được, gọi Rust thành công, lưu cấu hình và mở lại. QA chạy các ca thuộc đợt trên chính bản này và đính kèm mã nhận diện bản build.

**Mẫu một dòng biên bản**

| Build / mã ca BA | Thiết bị, firmware, driver, NIC hoặc mô phỏng | Tiền điều kiện và thao tác | Kỳ vọng / thực tế | Bằng chứng | Kết quả |
|---|---|---|---|---|---|
| … | … | … | … | Log theo mã thao tác, ảnh màn hình, clip hoặc xác nhận ở đầu nhận | Đạt / lỗi / chưa kiểm |

Với ca nhiều đích, ghi kết quả theo từng đích. Với ca hiệu năng, đính kèm độ trễ điều khiển p95, FPS, frame rơi, CPU, GPU, VRAM, thời lượng chạy và profile nguồn. Khi thiếu thiết bị hoặc ngưỡng chấp nhận, ghi rõ phép thử còn chờ và phần bằng chứng đã có.

## 4. Các quyết định còn mở

| Nội dung | Dữ liệu cần bổ sung | Ảnh hưởng đến bàn giao |
|---|---|---|
| Mã nguồn cũ, SDK và quyền sử dụng | Danh mục repository, SDK, tài liệu giao thức, thành phần được phép dùng và phân phối | Quyết định cách triển khai từng adapter và cách đóng gói thư viện. Dấu vết DLL trong bộ cài chưa xác lập quyền sử dụng. |
| Dữ liệu 4.2.0 | Mẫu cấu hình, preset, mapping và kết quả mong đợi trên bản cũ | Xác định định dạng và cách bảo toàn dữ liệu; ca hồi quy nâng cấp trong BA còn chờ mẫu. |
| Máy Windows và phần cứng lab | Phiên bản Windows, kiến trúc, CPU/GPU, RAM, model/firmware camera, panel, switcher, recorder, đầu ra và driver | Để mở danh sách máy/thiết bị hỗ trợ. Chỉ ghi nhận tương thích cho tổ hợp đã thử. |
| Chỉ tiêu media và hiệu năng | Profile nguồn, codec, độ phân giải, FPS, thời lượng, mức trễ và mất frame cho phép | Bố cục 4/9 ô là yêu cầu chức năng trong BA. Ngưỡng hiệu năng của các bố cục này chờ thống nhất. |
| Phát hành | Hình thức bộ cài, ký/phân phối, chính sách giá và kích hoạt Pro | Dùng cờ tính năng để kiểm hồi quy theo BA; cơ chế cấp phép thương mại còn mở. |
