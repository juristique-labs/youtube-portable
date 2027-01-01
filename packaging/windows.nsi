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
!define ARTIFACT "YouTube-Portable-${VERSION}-r1"
!endif
OutFile "${ARTIFACT}-Setup-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\YouTube Portable"
RequestExecutionLevel user
SetCompressor zlib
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

Section "$(Required)"
  SectionIn RO
  SetOutPath "$INSTDIR"
  ClearErrors
  ; Keep earlier manual installations and signed imports separate from this bundle.
  StrCpy $2 ""
  IfFileExists "$INSTDIR\outils\*.*" 0 installPayload
  GetTempFileName $2 "$INSTDIR"
  IfErrors failedBackup
  Delete "$2"
  StrCpy $2 "$2.previous-tools"
  Rename "$INSTDIR\outils" "$2"
  IfErrors failedBackup
  DetailPrint "Backup: $2"
  Goto installPayload
  failedBackup:
    SetErrorLevel 1
    Abort
  installPayload:
  ClearErrors
  File /r "payload\*"
  File "download.ico"
  IfFileExists "$INSTDIR\preferences.json" keepSettings
  StrCpy $0 "French"
  ${If} $LANGUAGE == ${LANG_ENGLISH}
    StrCpy $0 "English"
  ${ElseIf} $LANGUAGE == ${LANG_SPANISH}
    StrCpy $0 "Spanish"
  ${ElseIf} $LANGUAGE == ${LANG_SIMPCHINESE}
    StrCpy $0 "SimplifiedChinese"
  ${EndIf}
  FileOpen $1 "$INSTDIR\preferences.json" w
  FileWrite $1 '{"language":"$0"}'
  FileClose $1
  keepSettings:
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  IfErrors 0 +3
    SetErrorLevel 1
    Abort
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
  ; Leave previous-tools backups untouched. The manifest removes only named files.

  SetOutPath "$TEMP"
  !include "remove-files.nsh"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
