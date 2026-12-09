; Saat Poniku dihapus, hapus juga entri "jalankan saat Windows menyala".
!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Poniku"
!macroend
