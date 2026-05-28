!macro NSIS_HOOK_POSTINSTALL
  CreateShortCut "$DESKTOP\CodePrep.lnk" "$INSTDIR\codeprep.exe"
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Delete "$DESKTOP\CodePrep.lnk"
!macroend
