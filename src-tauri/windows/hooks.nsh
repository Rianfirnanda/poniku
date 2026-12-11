; Cilukba dulu bernama Poniku. Saat memasang, copot dulu Poniku supaya tidak ada
; dua poni sekaligus. Data pengguna tetap utuh: pencopot hanya menghapus data bila
; diberi /DELETEAPPDATA, dan Cilukba memakai folder data yang sama.
!macro NSIS_HOOK_PREINSTALL
  ReadRegStr $R0 HKCU "Software\Rianfirnanda\Poniku" ""
  ${If} $R0 == ""
    StrCpy $R0 "$LOCALAPPDATA\Poniku"
  ${EndIf}
  ${If} ${FileExists} "$R0\uninstall.exe"
    DetailPrint "Mengganti Poniku dengan Cilukba..."
    ; _?= membuat pemasang menunggu sampai pencopotan selesai (aplikasi ditutup otomatis).
    ExecWait '"$R0\uninstall.exe" /S _?=$R0'
    Delete "$R0\uninstall.exe"
    RMDir "$R0"
    DeleteRegKey HKCU "Software\Rianfirnanda\Poniku"
  ${EndIf}
!macroend

; Saat Cilukba dihapus, hapus juga entri "jalankan saat Windows menyala".
!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Cilukba"
!macroend
