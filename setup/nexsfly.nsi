; Programma di installazione di Nexsfly (solo per l'utente, senza permessi di amministratore)
Unicode true
; NSIS per Windows non ha la parte a 64 bit: li' l'installatore e' a 32 bit, ma il programma installato e' lo stesso
!if /FileExists "${NSISDIR}\Stubs\lzma_solid-amd64-unicode"
Target amd64-unicode
!else
Target x86-unicode
!endif
!include "MUI2.nsh"
!include "FileFunc.nsh"
!ifndef VER
!define VER "0.0.0"
!endif
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Nexsfly"
!define RUNKEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define OKKEY "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"
Name "Nexsfly"
OutFile "${OUT}"
InstallDir "$LOCALAPPDATA\Programs\Nexsfly"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ManifestDPIAware true
VIProductVersion "${VER}.0"
VIAddVersionKey "ProductName" "Nexsfly"
VIAddVersionKey "FileDescription" "Nexsfly Setup"
VIAddVersionKey "FileVersion" "${VER}"
VIAddVersionKey "ProductVersion" "${VER}"
VIAddVersionKey "LegalCopyright" "MIT License"
!define MUI_ICON "..\logo\icona.ico"
!define MUI_UNICON "..\logo\icona.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "lato.bmp"
!define MUI_FINISHPAGE_RUN "$INSTDIR\Nexsfly.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Italian"
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "SpanishInternational"
!insertmacro MUI_LANGUAGE "PortugueseBR"
!insertmacro MUI_LANGUAGE "Portuguese"
!insertmacro MUI_LANGUAGE "Dutch"
!insertmacro MUI_LANGUAGE "Catalan"
!insertmacro MUI_LANGUAGE "Swedish"
!insertmacro MUI_LANGUAGE "Danish"
!insertmacro MUI_LANGUAGE "Norwegian"
!insertmacro MUI_LANGUAGE "Finnish"
!insertmacro MUI_LANGUAGE "Icelandic"
!insertmacro MUI_LANGUAGE "Polish"
!insertmacro MUI_LANGUAGE "Czech"
!insertmacro MUI_LANGUAGE "Slovak"
!insertmacro MUI_LANGUAGE "Slovenian"
!insertmacro MUI_LANGUAGE "Croatian"
!insertmacro MUI_LANGUAGE "Bosnian"
!insertmacro MUI_LANGUAGE "Russian"
!insertmacro MUI_LANGUAGE "Ukrainian"
!insertmacro MUI_LANGUAGE "Belarusian"
!insertmacro MUI_LANGUAGE "Bulgarian"
!insertmacro MUI_LANGUAGE "Macedonian"
!insertmacro MUI_LANGUAGE "Serbian"
!insertmacro MUI_LANGUAGE "Greek"
!insertmacro MUI_LANGUAGE "Romanian"
!insertmacro MUI_LANGUAGE "Hungarian"
!insertmacro MUI_LANGUAGE "Japanese"
!insertmacro MUI_LANGUAGE "Korean"
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "TradChinese"
!insertmacro MUI_LANGUAGE "Vietnamese"
!insertmacro MUI_LANGUAGE "Indonesian"
!insertmacro MUI_LANGUAGE "Malay"
!insertmacro MUI_LANGUAGE "Turkish"
!insertmacro MUI_LANGUAGE "Estonian"
!insertmacro MUI_LANGUAGE "Latvian"
!insertmacro MUI_LANGUAGE "Lithuanian"
!insertmacro MUI_LANGUAGE "Albanian"
!insertmacro MUI_LANGUAGE "Basque"
!insertmacro MUI_LANGUAGE "Galician"
!insertmacro MUI_LANGUAGE "Afrikaans"

!insertmacro MUI_RESERVEFILE_LANGDLL

Function .onInit
  ; la lingua e' quella di Windows, senza chiedere: dentro l'app si puo' cambiare
FunctionEnd

Section "Nexsfly"
  nsExec::Exec 'taskkill /IM Nexsfly.exe /F'
  Pop $0
  Sleep 400
  SetOutPath "$INSTDIR"
  File "/oname=Nexsfly.exe" "${EXE}"
  File "..\LICENSE"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Nexsfly.lnk" "$INSTDIR\Nexsfly.exe"
  CreateShortcut "$DESKTOP\Nexsfly.lnk" "$INSTDIR\Nexsfly.exe"
  ; compare tra le app di avvio di Gestione attivita', spenta: la accende chi la vuole
  ReadRegStr $1 HKCU "${RUNKEY}" "Nexsfly"
  WriteRegStr HKCU "${RUNKEY}" "Nexsfly" '"$INSTDIR\Nexsfly.exe" --avvio'
  StrCmp $1 "" 0 +2
  WriteRegBin HKCU "${OKKEY}" "Nexsfly" 030000000000000000000000
  WriteRegStr HKCU "${UNKEY}" "DisplayName" "Nexsfly"
  WriteRegStr HKCU "${UNKEY}" "DisplayVersion" "${VER}"
  WriteRegStr HKCU "${UNKEY}" "Publisher" "Nexsfly"
  WriteRegStr HKCU "${UNKEY}" "DisplayIcon" "$INSTDIR\Nexsfly.exe"
  WriteRegStr HKCU "${UNKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNKEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNKEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${UNKEY}" "EstimatedSize" "$0"
  ; aggiornamento partito dall'app: la riapre
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/RIAVVIA" $1
  IfErrors fine
  Exec '"$INSTDIR\Nexsfly.exe"'
  fine:
SectionEnd

Section "Uninstall"
  nsExec::Exec 'taskkill /IM Nexsfly.exe /F'
  Pop $0
  Sleep 400
  Delete "$INSTDIR\Nexsfly.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Nexsfly.lnk"
  Delete "$DESKTOP\Nexsfly.lnk"
  ; via l'accesso a Spotify; lo stile resta, per chi la reinstalla
  Delete "$APPDATA\Nexsfly\accesso.bin"
  DeleteRegValue HKCU "${RUNKEY}" "Nexsfly"
  DeleteRegValue HKCU "${OKKEY}" "Nexsfly"
  DeleteRegKey HKCU "${UNKEY}"
SectionEnd
