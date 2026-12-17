; Registers "Plugcam Camera" after install and removes it before uninstall. Two cameras live in
; this folder, and the PC is in exactly one of two modes:
;   dshow  the DirectShow filter in plugcam_cam.dll (x64 for 64-bit apps, x86 for 32-bit apps);
;   mf     on Windows 11, the Media Foundation source plugcam_mf_<version>.dll (x64), which the
;          Frame Server loads. An upgrade keeps the mode it finds and never registers both.
; The installer is a 32-bit process, so 64-bit regsvr32 is reached through Sysnative and the
; 64-bit registry through SetRegView 64.

!define PLUGCAM_MF_CLSID_KEY "SOFTWARE\Classes\CLSID\{95018EAA-ABD3-4664-B473-F11857C814B6}"
!define PLUGCAM_DSHOW_CLSID_KEY "SOFTWARE\Classes\CLSID\{518D4949-2206-4A92-B74A-6CF1C7348605}"

Var PlugcamMode
Var PlugcamOldMf

; Sets $R9 to the 64-bit regsvr32.
!macro PLUGCAM_RESOLVE_REGSVR32_64
  ${If} ${FileExists} "$WINDIR\Sysnative\regsvr32.exe"
    StrCpy $R9 "$WINDIR\Sysnative\regsvr32.exe"
  ${Else}
    StrCpy $R9 "$WINDIR\System32\regsvr32.exe"
  ${EndIf}
!macroend

!macro PLUGCAM_REGSVR32 FLAGS
  !insertmacro PLUGCAM_RESOLVE_REGSVR32_64
  ExecWait '"$R9" ${FLAGS} "$INSTDIR\resources\plugcam_cam.dll"'
  ${If} ${FileExists} "$WINDIR\SysWOW64\regsvr32.exe"
    ExecWait '"$WINDIR\SysWOW64\regsvr32.exe" ${FLAGS} "$INSTDIR\resources\x86\plugcam_cam.dll"'
  ${EndIf}
!macroend

; A video app that has the camera open keeps plugcam_cam.dll loaded, and the Frame Server keeps
; plugcam_mf_<version>.dll loaded, so neither can be overwritten, but both can be renamed: move
; the old one aside and delete it now or after a reboot.
!macro PLUGCAM_MOVE_ASIDE FILE
  ${If} ${FileExists} "${FILE}"
    Delete "${FILE}.old"
    Rename "${FILE}" "${FILE}.old"
  ${EndIf}
!macroend

; The adb server Plugcam started keeps running after the app exits and holds adb.exe and its
; DLLs open. Ask it to exit; if it does not, its files are moved aside like the camera DLL.
!macro PLUGCAM_STOP_ADB
  ${If} ${FileExists} "$INSTDIR\resources\adb.exe"
    nsExec::Exec /TIMEOUT=5000 '"$INSTDIR\resources\adb.exe" kill-server'
    Pop $R9
  ${EndIf}
  !insertmacro PLUGCAM_MOVE_ASIDE "$INSTDIR\resources\adb.exe"
  !insertmacro PLUGCAM_MOVE_ASIDE "$INSTDIR\resources\AdbWinApi.dll"
  !insertmacro PLUGCAM_MOVE_ASIDE "$INSTDIR\resources\AdbWinUsbApi.dll"
!macroend

!macro PLUGCAM_DELETE_OLD
  Delete /REBOOTOK "$INSTDIR\resources\plugcam_cam.dll.old"
  Delete /REBOOTOK "$INSTDIR\resources\x86\plugcam_cam.dll.old"
  Delete /REBOOTOK "$INSTDIR\resources\plugcam_mf_${VERSION}.dll.old"
  Delete /REBOOTOK "$INSTDIR\resources\adb.exe.old"
  Delete /REBOOTOK "$INSTDIR\resources\AdbWinApi.dll.old"
  Delete /REBOOTOK "$INSTDIR\resources\AdbWinUsbApi.dll.old"
!macroend

!macro NSIS_HOOK_PREINSTALL
  ; The camera mode is registry truth: Media Foundation exactly when its source is registered
  ; and the DirectShow one is not.
  SetRegView 64
  ReadRegStr $PlugcamOldMf HKLM "${PLUGCAM_MF_CLSID_KEY}\InprocServer32" ""
  ReadRegStr $R6 HKLM "${PLUGCAM_DSHOW_CLSID_KEY}\InprocServer32" ""
  ${If} $PlugcamOldMf != ""
  ${AndIf} $R6 == ""
    StrCpy $PlugcamMode "mf"
  ${Else}
    StrCpy $PlugcamMode "dshow"
  ${EndIf}
  SetRegView 32
  !insertmacro PLUGCAM_STOP_ADB
  !insertmacro PLUGCAM_MOVE_ASIDE "$INSTDIR\resources\plugcam_cam.dll"
  !insertmacro PLUGCAM_MOVE_ASIDE "$INSTDIR\resources\x86\plugcam_cam.dll"
  !insertmacro PLUGCAM_MOVE_ASIDE "$INSTDIR\resources\plugcam_mf_${VERSION}.dll"
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ${If} $PlugcamMode == "mf"
    !insertmacro PLUGCAM_RESOLVE_REGSVR32_64
    ExecWait '"$R9" /s "$INSTDIR\resources\plugcam_mf_${VERSION}.dll"'
    ; The previous version's file, now replaced in the registry. It may still be loaded: delete it after a reboot then.
    ${If} $PlugcamOldMf != ""
    ${AndIf} $PlugcamOldMf != "$INSTDIR\resources\plugcam_mf_${VERSION}.dll"
      Delete /REBOOTOK "$PlugcamOldMf"
    ${EndIf}
  ${Else}
    !insertmacro PLUGCAM_REGSVR32 "/s"
  ${EndIf}
  !insertmacro PLUGCAM_DELETE_OLD
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro PLUGCAM_REGSVR32 "/u /s"
  SetRegView 64
  ReadRegStr $PlugcamOldMf HKLM "${PLUGCAM_MF_CLSID_KEY}\InprocServer32" ""
  SetRegView 32
  ${If} $PlugcamOldMf != ""
    ${If} ${FileExists} "$PlugcamOldMf"
      !insertmacro PLUGCAM_RESOLVE_REGSVR32_64
      ExecWait '"$R9" /u /s "$PlugcamOldMf"'
    ${EndIf}
    ; No orphaned registration, even when the file is already gone and regsvr32 could not run.
    SetRegView 64
    DeleteRegKey HKLM "${PLUGCAM_MF_CLSID_KEY}"
    SetRegView 32
  ${EndIf}
  !insertmacro PLUGCAM_STOP_ADB
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  !insertmacro PLUGCAM_DELETE_OLD
  ${If} $PlugcamOldMf != ""
    Delete /REBOOTOK "$PlugcamOldMf"
  ${EndIf}
!macroend
