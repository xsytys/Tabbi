Unicode True
SetCompressor lzma
RequestExecutionLevel user
!include "MUI2.nsh"
!include "x64.nsh"
!include "WinVer.nsh"
!include "FileFunc.nsh"
Name "Tabbi"
OutFile "..\dist\Tabbi-${TABBI_VERSION}-Setup-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\Tabbi"
BrandingText "Tabbi ${TABBI_VERSION}  /  x64"
!define APPKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Tabbi"
!define MUI_ICON "..\crates\gui\tabbi.ico"
!define MUI_UNICON "..\crates\gui\tabbi.ico"
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\Tabbi.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Russian"
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "PortugueseBR"
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "Japanese"
!insertmacro MUI_LANGUAGE "Korean"
!insertmacro MUI_LANGUAGE "Vietnamese"
LangString Busy ${LANG_ENGLISH} "Close Tabbi and its daemon, then retry. Check write access to the installation folder."
LangString Busy ${LANG_RUSSIAN} "Закройте Tabbi и фоновый процесс, затем повторите попытку. Проверьте доступ на запись в папку установки."
LangString Busy ${LANG_GERMAN} "Schließen Sie Tabbi und den Hintergrundprozess. Prüfen Sie die Schreibrechte für den Installationsordner."
LangString Busy ${LANG_SPANISH} "Cierre Tabbi y el proceso en segundo plano. Compruebe los permisos de escritura en la carpeta de instalación."
LangString Busy ${LANG_FRENCH} "Fermez Tabbi et son processus en arrière-plan. Vérifiez les droits en écriture dans le dossier d’installation."
LangString Busy ${LANG_PORTUGUESEBR} "Feche o Tabbi e o processo em segundo plano. Verifique a permissão de gravação na pasta de instalação."
LangString Busy ${LANG_SIMPCHINESE} "请关闭 Tabbi 及其后台进程，检查安装文件夹的写入权限后重试。"
LangString Busy ${LANG_JAPANESE} "Tabbi とバックグラウンドプロセスを終了し、インストール先の書き込み権限を確認してください。"
LangString Busy ${LANG_KOREAN} "Tabbi와 백그라운드 프로세스를 종료하고 설치 폴더의 쓰기 권한을 확인한 후 다시 시도하세요."
LangString Busy ${LANG_VIETNAMESE} "Đóng Tabbi và tiến trình nền. Kiểm tra quyền ghi vào thư mục cài đặt rồi thử lại."
Var TestOnly
!macro Mode
  SetShellVarContext current
  SetRegView 64
  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/TESTONLY" $R1
  IfErrors +2 0
  StrCpy $TestOnly "1"
!macroend
Function .onInit
 !insertmacro Mode
 ${IfNot} ${AtLeastWin10}
 ${OrIfNot} ${IsNativeAMD64}
   MessageBox MB_ICONSTOP "Windows 10 / 11 x64"
   Abort
 ${EndIf}
FunctionEnd
Function un.onInit
 !insertmacro Mode
FunctionEnd
!macro RequirePlain Name
  System::Call 'kernel32::GetFileAttributesW(w "${Name}") i .r8'
  ${If} $8 != -1
    IntOp $8 $8 & 0x400
    ${If} $8 != 0
      MessageBox MB_ICONSTOP "$(Busy)" /SD IDOK
      Abort
    ${EndIf}
  ${EndIf}
!macroend
!macro CheckPaths
  StrCpy $7 "$INSTDIR"
  ${DoWhile} $7 != ""
    !insertmacro RequirePlain "$7"
    ${GetParent} "$7" $6
    ${IfThen} $6 == $7 ${|} ${ExitDo} ${|}
    StrCpy $7 "$6"
  ${Loop}
  !insertmacro RequirePlain "$INSTDIR\licenses"
  !insertmacro RequirePlain "$INSTDIR\Uninstall.exe"
  !include "${CHECKS}"
!macroend
!macro CheckBinary FileName
  ${If} ${FileExists} "$INSTDIR\${FileName}"
    ClearErrors
    FileOpen $0 "$INSTDIR\${FileName}" a
    ${If} ${Errors}
      Goto locked
    ${EndIf}
    FileClose $0
  ${EndIf}
!macroend
Section "Tabbi"
  ${If} ${FileExists} "$INSTDIR\portable.flag"
    MessageBox MB_ICONSTOP "Tabbi Portable — $INSTDIR" /SD IDOK
    Abort
  ${EndIf}
 check:
  !insertmacro CheckPaths
  !insertmacro CheckBinary "Tabbi.exe"
  !insertmacro CheckBinary "tabbi-cli.exe"
  !insertmacro CheckBinary "Tabbi.Service.exe"
  !insertmacro CheckBinary "WebView2Loader.dll"
  Goto ready
 locked:
  MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(Busy)" /SD IDCANCEL IDRETRY check
  Abort
 ready:
  SetOutPath "$INSTDIR"
  File "${PAYLOAD}\Tabbi.exe"
  File "${PAYLOAD}\tabbi-cli.exe"
  File "${PAYLOAD}\Tabbi.Service.exe"
  File "${PAYLOAD}\WebView2Loader.dll"
  File "${PAYLOAD}\LICENSE"
  File "${PAYLOAD}\NOTICE.md"
  File "${PAYLOAD}\README*.md"
  File "${PAYLOAD}\Tabbi-source.zip"
  SetOutPath "$INSTDIR\licenses"
  File "${PAYLOAD}\licenses\*"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  ${If} $TestOnly != "1"
   CreateShortcut "$SMPROGRAMS\Tabbi.lnk" "$INSTDIR\Tabbi.exe"
   CreateShortcut "$DESKTOP\Tabbi.lnk" "$INSTDIR\Tabbi.exe"
   WriteRegStr HKCU "${APPKEY}" "DisplayName" "Tabbi"
   WriteRegStr HKCU "${APPKEY}" "DisplayVersion" "${TABBI_VERSION}"
   WriteRegStr HKCU "${APPKEY}" "DisplayIcon" "$INSTDIR\Tabbi.exe"
   WriteRegStr HKCU "${APPKEY}" "InstallLocation" "$INSTDIR"
   WriteRegStr HKCU "${APPKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
   WriteRegDWORD HKCU "${APPKEY}" "NoModify" 1
   WriteRegDWORD HKCU "${APPKEY}" "NoRepair" 1
  ${EndIf}
SectionEnd
Section "Uninstall"
 !insertmacro CheckPaths
 ${If} $TestOnly != "1"
  ExecWait '"$INSTDIR\Tabbi.exe" --exit'
  Sleep 500
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Tabbi"
  ${If} $0 == '"$INSTDIR\Tabbi.exe" --tray'
   DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Tabbi"
  ${EndIf}
  DeleteRegKey HKCU "${APPKEY}"
  Delete "$SMPROGRAMS\Tabbi.lnk"
  Delete "$DESKTOP\Tabbi.lnk"
 ${EndIf}
 Delete "$INSTDIR\Tabbi.exe"
 Delete "$INSTDIR\tabbi-cli.exe"
 Delete "$INSTDIR\Tabbi.Service.exe"
 Delete "$INSTDIR\WebView2Loader.dll"
 Delete "$INSTDIR\LICENSE"
 Delete "$INSTDIR\NOTICE.md"
 Delete "$INSTDIR\README.md"
 Delete "$INSTDIR\README.ru.md"
 Delete "$INSTDIR\Tabbi-source.zip"
 !include "${CLEANUP}"
 RMDir "$INSTDIR\licenses"
 Delete "$INSTDIR\Uninstall.exe"
 RMDir "$INSTDIR"
SectionEnd
