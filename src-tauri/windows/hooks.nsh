; EduLauncher NSIS hooks.
; The finish page starts the app when 마침 is clicked. Do not start it here.

!macro NSIS_HOOK_POSTINSTALL
  File /oname=$INSTDIR\ailauncher_pane.dll "..\..\ailauncher_pane.dll"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  Delete "$APPDATA\Microsoft\Windows\SendTo\교육업무 런처.lnk"
  DeleteRegKey HKCU "Software\Classes\CLSID\{8F4C2A91-6B37-4E15-9D80-C1A54E7B2F60}"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\Desktop\NameSpace\{8F4C2A91-6B37-4E15-9D80-C1A54E7B2F60}"
!macroend
