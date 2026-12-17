Unicode true
!include "x64.nsh"
Name "Omen Xtreme"
OutFile "OmenXtreme-3.4.0-Setup.exe"
RequestExecutionLevel admin
Icon "falcon.ico"
SetCompressor /SOLID lzma
AutoCloseWindow true
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\OmenXtreme"
!macro RunSetup stage
  nsExec::ExecToLog '"$SYSDIR\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "$INSTDIR\setup.ps1" ${stage}'
  Pop $0
  StrCmp $0 "0" +3
  MessageBox MB_ICONSTOP "Could not complete ${stage}. Check Task Scheduler and retry."
  Abort
!macroend
Section
  ${IfNot} ${RunningX64}
    Abort "64-bit Windows required"
  ${EndIf}
  SetRegView 64
  ${DisableX64FSRedirection}
  StrCpy $INSTDIR "$PROGRAMFILES64\Victus Control"
  SetOutPath "$INSTDIR"
  File "setup.ps1"
  !insertmacro RunSetup Prepare
  File /oname=OmenXtreme.exe "target\release\victus-control.exe"
  File "falcon.ico"
  File "LICENSE.md"
  File "OMENCORE-LICENSE.txt"
  File "THIRD-PARTY-NOTICES.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKLM ${KEY} "DisplayName" "Omen Xtreme"
  WriteRegStr HKLM ${KEY} "DisplayVersion" "3.4.0"
  WriteRegStr HKLM ${KEY} "DisplayIcon" "$INSTDIR\OmenXtreme.exe"
  WriteRegStr HKLM ${KEY} "UninstallString" '"$INSTDIR\Uninstall.exe"'
  !insertmacro RunSetup Finish
SectionEnd
Section "Uninstall"
  SetRegView 64
  ${DisableX64FSRedirection}
  StrCpy $INSTDIR "$PROGRAMFILES64\Victus Control"
  !insertmacro RunSetup Remove
  Delete "$INSTDIR\setup.ps1"
  Delete "$INSTDIR\OmenXtreme.exe"
  Delete "$INSTDIR\falcon.ico"
  Delete "$INSTDIR\LICENSE.md"
  Delete "$INSTDIR\OMENCORE-LICENSE.txt"
  Delete "$INSTDIR\THIRD-PARTY-NOTICES.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKLM ${KEY}
SectionEnd
