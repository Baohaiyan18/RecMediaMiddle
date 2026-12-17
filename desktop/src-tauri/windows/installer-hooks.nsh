; Hook cho bộ cài NSIS của Tauri (installMode perMachine nên bộ cài chạy với quyền admin).
; Cho phép RecMedia nhận kết nối từ LAN (VISCA listener, telemetry APC-R, cầu nối API)
; trên mạng Private/Domain. Mạng camera bị Windows xếp "Public" thì cần đổi sang Private.
!define MC_FIREWALL_RULE "RecMedia"
; Bản 0.1.0 mang tên "Middle Control": khóa gỡ cài đặt và rule firewall cũ.
!define MC_LEGACY_UNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Middle Control"
!define MC_LEGACY_FIREWALL_RULE "Middle Control (RecMedia)"

!macro NSIS_HOOK_PREINSTALL
  ; Gỡ im lặng bản "Middle Control" cũ để không còn hai bản song song.
  ; Dữ liệu và log nằm theo identifier (không đổi) nên được giữ nguyên.
  ReadRegStr $0 SHCTX "${MC_LEGACY_UNINSTKEY}" "InstallLocation"
  ${If} $0 != ""
    StrCpy $1 $0 1
    ${If} $1 == '"'
      StrCpy $0 $0 -1 1
    ${EndIf}
    ${If} ${FileExists} "$0\uninstall.exe"
      DetailPrint "Gỡ bản cũ Middle Control tại $0"
      ExecWait '"$0\uninstall.exe" /S _?=$0' $1
      Delete "$0\uninstall.exe"
      RMDir "$0"
    ${EndIf}
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  DetailPrint "Thêm rule Windows Firewall: ${MC_FIREWALL_RULE}"
  ; Xóa rule cũ (kể cả tên cũ) trước để cài đè không tạo rule trùng.
  nsExec::ExecToLog '"$SYSDIR\netsh.exe" advfirewall firewall delete rule name="${MC_LEGACY_FIREWALL_RULE}"'
  Pop $0
  nsExec::ExecToLog '"$SYSDIR\netsh.exe" advfirewall firewall delete rule name="${MC_FIREWALL_RULE}"'
  Pop $0
  nsExec::ExecToLog '"$SYSDIR\netsh.exe" advfirewall firewall add rule name="${MC_FIREWALL_RULE}" dir=in action=allow program="$INSTDIR\${MAINBINARYNAME}.exe" enable=yes profile=private,domain'
  Pop $0
  ${If} $0 != 0
    DetailPrint "Không thêm được rule firewall (mã $0). Windows sẽ hỏi khi RecMedia mở cổng lần đầu."
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DetailPrint "Xóa rule Windows Firewall: ${MC_FIREWALL_RULE}"
  nsExec::ExecToLog '"$SYSDIR\netsh.exe" advfirewall firewall delete rule name="${MC_FIREWALL_RULE}"'
  Pop $0
!macroend
