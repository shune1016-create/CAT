; CAT 설치 마법사 추가 동작
; - 설치 폴더의 database 폴더를 일반 사용자도 쓸 수 있게 연다.
;   (.CAT 파일을 더블클릭하면 앱이 관리자 권한 없이 이 폴더로 복사해야 하기 때문)
; - 바탕화면 바로가기는 Tauri 기본 마법사가 만든다 (완료 화면의 체크박스).

!macro NSIS_HOOK_POSTINSTALL
  CreateDirectory "$INSTDIR\database"
  ; *S-1-5-32-545 = Users 그룹 (언어와 상관없는 이름)
  nsExec::ExecToLog 'icacls "$INSTDIR\database" /grant *S-1-5-32-545:(OI)(CI)M /T /Q'
  ; 바탕화면 바로가기 (조용한 업데이트 때는 이미 있으면 그대로 둠)
  IfFileExists "$DESKTOP\CAT.lnk" +2 0
    CreateShortCut "$DESKTOP\CAT.lnk" "$INSTDIR\CAT.exe" "" "$INSTDIR\CAT.exe" 0
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Delete "$DESKTOP\CAT.lnk"
!macroend
