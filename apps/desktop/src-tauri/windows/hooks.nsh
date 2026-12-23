; Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
; SPDX-License-Identifier: AGPL-3.0-only

; What the installer does besides copying files: the command line that comes
; with the app is found by every terminal. NSIS would cut off a long list of
; folders, so the program changes the list itself.

!macro TellTerminals
  ; WM_SETTINGCHANGE to every window
  SendMessage 0xFFFF 0x001A 0 "STR:Environment" /TIMEOUT=3000
!macroend

!macro NSIS_HOOK_PREINSTALL
  ; An agent may be running `prowess mcp`. Its file cannot be replaced, but it
  ; can be moved out of the way. The next installation deletes it.
  Delete "$INSTDIR\ns*.tmp"
  IfFileExists "$INSTDIR\prowess.exe" 0 +5
    GetTempFileName $0 "$INSTDIR"
    Delete "$0"
    Rename "$INSTDIR\prowess.exe" "$0"
    Delete "$0"
!macroend

!macro NSIS_HOOK_POSTINSTALL
  nsExec::Exec '"$INSTDIR\prowess.exe" path add'
  Pop $0
  !insertmacro TellTerminals
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec '"$INSTDIR\prowess.exe" path remove'
  Pop $0
  !insertmacro TellTerminals
  Delete "$INSTDIR\ns*.tmp"
!macroend
