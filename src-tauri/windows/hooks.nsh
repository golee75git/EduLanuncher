; EduLauncher NSIS hooks.
; The finish page starts the app when 마침 is clicked. Do not start it here.

; 탐색기나 저장 창이 DLL을 잡고 있으면 덮어쓸 수 없어 이름을 먼저 바꾼다.
; 지난 판의 비켜 둔 파일을 아직 쓰는 프로그램이 있을 수 있어 매번 새 이름을 쓴다.
!macro PANE_SET_ASIDE NAME
  Delete "$INSTDIR\${NAME}.old"
  Delete "$INSTDIR\${NAME}.*.old"
  Push $0
  System::Call 'kernel32::GetTickCount()i.r0'
  Rename "$INSTDIR\${NAME}" "$INSTDIR\${NAME}.$0.old"
  Delete /REBOOTOK "$INSTDIR\${NAME}.$0.old"
  Pop $0
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !insertmacro PANE_SET_ASIDE "ailauncher_pane.dll"
  !insertmacro PANE_SET_ASIDE "ailauncher_pane32.dll"
  File /oname=$INSTDIR\ailauncher_pane.dll "..\..\ailauncher_pane.dll"
  File /oname=$INSTDIR\ailauncher_pane32.dll "..\..\..\i686-pc-windows-msvc\release\ailauncher_pane.dll"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  Delete "$APPDATA\Microsoft\Windows\SendTo\교육업무 런처.lnk"
  DeleteRegKey HKCU "Software\Classes\CLSID\{8F4C2A91-6B37-4E15-9D80-C1A54E7B2F60}"
  DeleteRegKey HKCU "Software\Classes\Wow6432Node\CLSID\{8F4C2A91-6B37-4E15-9D80-C1A54E7B2F60}"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\Desktop\NameSpace\{8F4C2A91-6B37-4E15-9D80-C1A54E7B2F60}"
  !insertmacro PANE_SET_ASIDE "ailauncher_pane.dll"
  !insertmacro PANE_SET_ASIDE "ailauncher_pane32.dll"
!macroend
