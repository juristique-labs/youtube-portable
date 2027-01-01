; YouTube Portable — Apache-2.0
Unicode True
!define MUI_ICON "download.ico"
!define MUI_UNICON "download.ico"
!include "MUI2.nsh"
!include "x64.nsh"
!include "LogicLib.nsh"
!ifndef VERSION
!error "Define VERSION"
!endif
!define PRODUCT "YouTube Portable"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\JuristiqueLabs.YouTubePortable"
Name "${PRODUCT} ${VERSION}"
!ifndef ARTIFACT
!define ARTIFACT "YouTube-Portable-${VERSION}"
!endif
OutFile "${ARTIFACT}-Setup-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\YouTube Portable"
RequestExecutionLevel user
SetCompressor /SOLID lzma
SetCompressorDictSize 16
SetOverwrite on
ShowInstDetails show
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${PRODUCT}"
VIAddVersionKey "FileDescription" "${PRODUCT} Setup"
VIAddVersionKey "CompanyName" "Juristique Labs"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2026 Pascal FROMAGER"
!define MUI_ABORTWARNING
!define MUI_COMPONENTSPAGE_NODESC
!define MUI_LANGDLL_ALLLANGUAGES
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_RESERVEFILE_LANGDLL

LangString Required ${LANG_FRENCH} "Application, outils et notices"
LangString Required ${LANG_ENGLISH} "Application, tools and notices"
LangString Required ${LANG_SPANISH} "Aplicación, herramientas y avisos"
LangString Required ${LANG_SIMPCHINESE} "应用、工具和许可说明"
LangString DesktopLink ${LANG_FRENCH} "Raccourci sur le Bureau"
LangString DesktopLink ${LANG_ENGLISH} "Desktop shortcut"
LangString DesktopLink ${LANG_SPANISH} "Acceso directo en el escritorio"
LangString DesktopLink ${LANG_SIMPCHINESE} "桌面快捷方式"

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "Windows x64 required."
    Abort
  ${EndIf}
  ${IfNot} ${Silent}
    !insertmacro MUI_LANGDLL_DISPLAY
  ${EndIf}
  SetShellVarContext current
FunctionEnd

Var Txn
Var UndoPath
Var UndoState
Var RecoveryError
Var KeepSigned

LangString BadInstall ${LANG_FRENCH} "Installation interrompue. Fermez le programme et vérifiez les droits et l’espace disque. Les fichiers précédents ont été conservés."
LangString BadInstall ${LANG_ENGLISH} "Setup stopped. Close the app and check permissions and free space. The previous files were retained."
LangString BadInstall ${LANG_SPANISH} "Se interrumpió la instalación. Cierre el programa y compruebe los permisos y el espacio disponible. Se conservaron los archivos anteriores."
LangString BadInstall ${LANG_SIMPCHINESE} "安装已停止。请关闭应用，检查权限和可用空间。原有文件已保留。"
LangString Recovery ${LANG_FRENCH} "Restauration incomplète. Conservez $Txn et fermez les applications qui utilisent ce dossier."
LangString Recovery ${LANG_ENGLISH} "Recovery incomplete. Keep $Txn and close other applications using this folder."
LangString Recovery ${LANG_SPANISH} "Restauración incompleta. Conserve $Txn y cierre los programas que utilizan esta carpeta."
LangString Recovery ${LANG_SIMPCHINESE} "恢复未完成。请保留 $Txn 并关闭正在使用此目录的应用。"

; Only paths generated from the packaged manifest participate in the transaction.
!macro SafeDirectory relative
  System::Call 'kernel32::GetFileAttributesW(w "$INSTDIR\${relative}") i .r4'
  ${If} $4 != -1
    IntOp $4 $4 & 0x410
    ${If} $4 != 16
      Goto rollback
    ${EndIf}
  ${EndIf}
  ClearErrors
  CreateDirectory "$INSTDIR\${relative}"
  CreateDirectory "$Txn\old\${relative}"
  IfErrors rollback
!macroend

!macro Publish relative
  StrCpy $UndoPath "${relative}"
  Call ReplaceFile
  IfErrors rollback
!macroend

Function ReplaceFile
  ClearErrors
  ; A signed import is user-selected. Keep it and verify it before commit.
  ${If} $KeepSigned == 1
  ${AndIf} $UndoPath == "outils\yt-dlp.exe"
    Return
  ${EndIf}
  IfFileExists "$Txn\new\$UndoPath" 0 reject
  IfFileExists "$INSTDIR\$UndoPath" 0 fresh
  System::Call 'kernel32::GetFileAttributesW(w "$INSTDIR\$UndoPath") i .r4'
  IntOp $4 $4 & 0x410
  IntCmp $4 0 0 reject reject
  Rename "$INSTDIR\$UndoPath" "$Txn\old\$UndoPath"
  IfErrors reject
  Push 1
  Goto savePath
  fresh:
    Push 0
  savePath:
    Push $UndoPath
    Rename "$Txn\new\$UndoPath" "$INSTDIR\$UndoPath"
    Return
  reject:
    SetErrors
FunctionEnd

; A path is pushed only after its old file was saved or known absent.
; If the new file is still in staging, no destination needs to be removed.
Function Rollback
  StrCpy $RecoveryError 0
  nextEntry:
    Pop $UndoPath
    StrCmp $UndoPath "" finished
    Pop $UndoState
    ClearErrors
    IfFileExists "$Txn\new\$UndoPath" restore
    Delete "$INSTDIR\$UndoPath"
    IfErrors problem
  restore:
    StrCmp $UndoState 0 nextEntry
    Rename "$Txn\old\$UndoPath" "$INSTDIR\$UndoPath"
    IfErrors problem nextEntry
  problem:
    StrCpy $RecoveryError 1
    Goto nextEntry
  finished:
FunctionEnd

Function ClearTransaction
  SetOutPath "$INSTDIR"
  ; Delete only the generated set of managed files. No recursive deletion.
  !include "cleanup.nsh"
  RMDir "$Txn\new"
  RMDir "$Txn\old"
  RMDir "$Txn"
FunctionEnd

Section "$(Required)"
  SectionIn RO
  ClearErrors
  SetOutPath "$INSTDIR"
  IfErrors fail
  StrCpy $Txn "$INSTDIR\.ytp-transaction"
  ; Same-volume moves, and at most one recovery set even on a second invocation.
  System::Call 'kernel32::CreateDirectoryW(w "$Txn", p 0) i .r4'
  StrCmp $4 0 reserved
  ClearErrors
  SetOutPath "$Txn\new"
  IfErrors failStage
  SetOverwrite try
  File /r "payload\*"
  File "download.ico"
  WriteUninstaller "$Txn\new\Uninstall.exe"
  IfErrors failStage
  IfFileExists "$INSTDIR\preferences.json" keepSettings
  StrCpy $0 "French"
  ${If} $LANGUAGE == ${LANG_ENGLISH}
    StrCpy $0 "English"
  ${ElseIf} $LANGUAGE == ${LANG_SPANISH}
    StrCpy $0 "Spanish"
  ${ElseIf} $LANGUAGE == ${LANG_SIMPCHINESE}
    StrCpy $0 "SimplifiedChinese"
  ${EndIf}
  FileOpen $1 "$Txn\new\preferences.json" w
  IfErrors failStage
  FileWrite $1 '{"language":"$0"}'
  FileClose $1
  IfErrors failStage
  keepSettings:
  SetOutPath "$INSTDIR"
  Push ""
  StrCpy $KeepSigned 0
  IfFileExists "$INSTDIR\outils\yt-dlp.signed" 0 ready
  IfFileExists "$INSTDIR\outils\yt-dlp.exe" 0 ready
  StrCpy $KeepSigned 1
  ready:
  !include "publish.nsh"
  IfFileExists "$INSTDIR\preferences.json" skipSettings
  !insertmacro Publish "preferences.json"
  skipSettings:
  ClearErrors
  StrCpy $3 -1
  ExecWait '"$INSTDIR\YouTube-Portable.exe" --check-installation' $3
  IfErrors rollback
  StrCmp $3 0 commit rollback

  rollback:
    Call Rollback
    StrCmp $RecoveryError 0 failStage
  reserved:
    SetErrorLevel 2
    MessageBox MB_ICONSTOP "$(Recovery)" /SD IDOK
    Abort
  failStage:
    Call ClearTransaction
  fail:
    SetErrorLevel 1
    MessageBox MB_ICONSTOP "$(BadInstall)" /SD IDOK
    Abort
  commit:
    Pop $UndoPath
    StrCmp $UndoPath "" committed
    Pop $UndoState
    Goto commit
  committed:
    Call ClearTransaction
  ${If} $INSTDIR == "$LOCALAPPDATA\Programs\YouTube Portable"
    WriteRegStr HKCU "${KEY}" "DisplayName" "${PRODUCT}"
    WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${KEY}" "Publisher" "Juristique Labs"
    WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\download.ico"
    WriteRegStr HKCU "${KEY}" "UninstallString" '$\"$INSTDIR\Uninstall.exe$\"'
    WriteRegDWORD HKCU "${KEY}" "NoModify" 1
    WriteRegDWORD HKCU "${KEY}" "NoRepair" 1
    CreateShortCut "$SMPROGRAMS\YouTube Portable.lnk" "$INSTDIR\YouTube-Portable.exe" "" "$INSTDIR\download.ico" 0
  ${Else}
    CreateShortCut "$INSTDIR\Menu.lnk" "$INSTDIR\YouTube-Portable.exe" "" "$INSTDIR\download.ico" 0
  ${EndIf}
SectionEnd
Section /o "$(DesktopLink)"
  ${If} $INSTDIR == "$LOCALAPPDATA\Programs\YouTube Portable"
    CreateShortCut "$DESKTOP\YouTube Portable.lnk" "$INSTDIR\YouTube-Portable.exe" "" "$INSTDIR\download.ico" 0
  ${EndIf}
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  ${If} $INSTDIR == "$LOCALAPPDATA\Programs\YouTube Portable"
    DeleteRegKey HKCU "${KEY}"
    Delete "$SMPROGRAMS\YouTube Portable.lnk"
    Delete "$DESKTOP\YouTube Portable.lnk"
  ${Else}
    Delete "$INSTDIR\Menu.lnk"
  ${EndIf}
  Delete "$INSTDIR\download.ico"
  ; Settings, videos and files not managed by this installer must survive.
  ; Preserve backups of unknown provenance and signed imports.

  SetOutPath "$TEMP"
  !include "remove-files.nsh"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
