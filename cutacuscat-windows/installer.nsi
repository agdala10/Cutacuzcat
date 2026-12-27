!define APPNAME "Cutacuzcat"
!define COMPANY "Agdala"
!define DESCRIPTION "Navegador web liviano y seguro"
!define VERSION "0.1.0"
!define EXE "dist\Cutacuzcat.exe"

Name "${APPNAME}"
OutFile "dist\Cutacuzcat-Setup-${VERSION}.exe"
InstallDir "$PROGRAMFILES64\${APPNAME}"
RequestExecutionLevel admin

Page directory
Page instfiles

Section "Install"
  SetOutPath "$INSTDIR"
  File "${EXE}"
  File "assets\logo.png"
  CreateShortcut "$DESKTOP\Cutacuzcat.lnk" "$INSTDIR\Cutacuzcat.exe"
  CreateDirectory "$SMPROGRAMS\${APPNAME}"
  CreateShortcut "$SMPROGRAMS\${APPNAME}\Cutacuzcat.lnk" "$INSTDIR\Cutacuzcat.exe"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\Cutacuzcat.exe"
  Delete "$INSTDIR\logo.png"
  Delete "$INSTDIR\Uninstall.exe"
  Delete "$DESKTOP\Cutacuzcat.lnk"
  Delete "$SMPROGRAMS\${APPNAME}\Cutacuzcat.lnk"
  RMDir "$SMPROGRAMS\${APPNAME}"
  RMDir "$INSTDIR"
SectionEnd
