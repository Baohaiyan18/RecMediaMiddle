; Hook cho bộ cài NSIS của Tauri (installMode perMachine nên bộ cài chạy với quyền admin).
; Cho phép Middle Control nhận kết nối từ LAN (VISCA listener, telemetry APC-R, cầu nối API)
; trên mạng Private/Domain. Mạng camera bị Windows xếp "Public" thì cần đổi sang Private.
!define MC_FIREWALL_RULE "Middle Control (RecMedia)"

!macro NSIS_HOOK_POSTINSTALL
  DetailPrint "Thêm rule Windows Firewall: ${MC_FIREWALL_RULE}"
  ; Xóa rule cũ trước để cài đè không tạo rule trùng.
  nsExec::ExecToLog '"$SYSDIR\netsh.exe" advfirewall firewall delete rule name="${MC_FIREWALL_RULE}"'
  Pop $0
  nsExec::ExecToLog '"$SYSDIR\netsh.exe" advfirewall firewall add rule name="${MC_FIREWALL_RULE}" dir=in action=allow program="$INSTDIR\${MAINBINARYNAME}.exe" enable=yes profile=private,domain'
  Pop $0
  ${If} $0 != 0
    DetailPrint "Không thêm được rule firewall (mã $0). Windows sẽ hỏi khi Middle Control mở cổng lần đầu."
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DetailPrint "Xóa rule Windows Firewall: ${MC_FIREWALL_RULE}"
  nsExec::ExecToLog '"$SYSDIR\netsh.exe" advfirewall firewall delete rule name="${MC_FIREWALL_RULE}"'
  Pop $0
!macroend
