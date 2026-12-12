# Middle Control · Bộ thử Windows x64 ngày 12/12/2026

Bản debug nội bộ dành cho QA trên máy phát triển. Chưa ký phát hành hoặc xác nhận trên Windows sạch. Không dùng để vận hành thiết bị thật.

## Kiểm tra và chạy

1. Giải nén cả gói. Từ PowerShell tại thư mục chứa SHA256SUMS.txt, kiểm tra từng tệp trước khi chạy. Đối chiếu thêm mã SHA-256 của ZIP với báo cáo trong kho mã.

   ```powershell
   Get-Content SHA256SUMS.txt | ForEach-Object {
     $hash, $file = $_ -split '  ', 2
     if ((Get-FileHash -LiteralPath $file -Algorithm SHA256 -ErrorAction Stop).Hash -ne $hash) { throw $file }
   }
   ```

2. Dùng Windows x64 có Microsoft Edge WebView2 Runtime. Nếu thiếu, cài Evergreen Runtime x64 của Microsoft. Giữ WebView2Loader.dll cùng thư mục với mỗi EXE. Mở current\middle-control.exe để thử độc lập. Thư mục installer chứa NSIS của bản hiện tại. Chỉ chạy bộ cài trên máy thử đã sao lưu.
3. Trong Overview chọn CAM 1, gửi WB 3200 K, kiểm phản hồi trên CAM 1 và xác nhận CAM 2 giữ giá trị cũ. Trong Multi View 9, chọn CAM 9, ngắt rồi nối hình bằng Enter và kiểm đúng ô.
4. Video mạng cần FFmpeg riêng trong PATH hoặc MIDDLE_FFMPEG. Phát RTSP cần thêm MediaMTX. Cặp đã thử là FFmpeg 9.1 essentials có libx264 và MediaMTX v1.22.1. Từ thư mục giải nén chạy `mediamtx mediamtx-local.yml`, chọn Phát RTSP rồi đọc `rtsp://127.0.0.1:8554/live` bằng RTSP/TCP. Relay chỉ mở trên máy này, không yêu cầu mật khẩu. Dừng phát và đóng relay sau khi thử.

## Sao lưu và phục hồi

Đóng ứng dụng. Sao lưu riêng %APPDATA%\studio.recmedia.middlecontrol\simulation-v1.json hoặc file trong MIDDLE_CONTROL_SIM_DIR nếu đã đặt. Ghi lại bản chạy, CAM, mapping và giá trị iris trong preset. URL phiên và profile hiển thị WebView2 nằm ngoài phạm vi bản sao.

Để quay về EXE của commit 98ae896, đóng bản mới và lưu riêng cấu hình mới. Khôi phục đúng file sao lưu ban đầu rồi mở previous\middle-control.exe. Đối chiếu binding và CAM trước khi recall. Hai bản dùng chung schema mô phỏng. Bản previous là EXE và DLL trích từ NSIS cũ. Gói chưa kiểm hạ phiên bản bằng bộ cài, nhập dữ liệu 4.2.0, camera hay recorder vật lý, HDMI, SDI hoặc OBS qua LAN.
