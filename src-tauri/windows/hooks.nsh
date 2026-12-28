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

; DIR의 바로가기 가운데 $R8을 가리키는 것만 지운다. 이름을 바꾼 것도 잡힌다.
!macro REMOVE_LINKS_TO_R8 DIR
  FindFirst $R6 $R7 "${DIR}\*.lnk"
  ${DoWhile} $R7 != ""
    !insertmacro IsShortcutTarget "${DIR}\$R7" "$R8"
    Pop $R9
    ${If} $R9 = 1
      Delete "${DIR}\$R7"
    ${EndIf}
    FindNext $R6 $R7
  ${Loop}
  FindClose $R6
!macroend

; 이름이 EduLauncher이던 판(0.1.175까지)은 다른 프로그램으로 설치되어 아이콘이 둘이 된다.
; 두 판이 함께 쓰는 자료 폴더(com.edulauncher.app)는 건드리지 않는다.
!macro REMOVE_OLD_EDULAUNCHER
  Push $0
  Push $1
  Push $2
  Push $3
  StrCpy $R8 "$LOCALAPPDATA\EduLauncher\edulauncher.exe"
  !insertmacro REMOVE_LINKS_TO_R8 "$DESKTOP"
  !insertmacro REMOVE_LINKS_TO_R8 "$SMPROGRAMS"
  !insertmacro REMOVE_LINKS_TO_R8 "$SMSTARTUP"
  ${If} ${FileExists} "$R8"
    nsis_tauri_utils::KillProcessCurrentUser "edulauncher.exe"
    Pop $R9
    Sleep 500
    Delete "$R8"
    ${IfNot} ${FileExists} "$R8"
      Delete "$LOCALAPPDATA\EduLauncher\THIRD_PARTY_NOTICES.txt"
      Delete "$LOCALAPPDATA\EduLauncher\uninstall.exe"
      RMDir "$LOCALAPPDATA\EduLauncher"
      DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\EduLauncher"
    ${EndIf}
  ${EndIf}
  Pop $3
  Pop $2
  Pop $1
  Pop $0
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !insertmacro REMOVE_OLD_EDULAUNCHER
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
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel" "{8F4C2A91-6B37-4E15-9D80-C1A54E7B2F60}"
  !insertmacro PANE_SET_ASIDE "ailauncher_pane.dll"
  !insertmacro PANE_SET_ASIDE "ailauncher_pane32.dll"
!macroend
