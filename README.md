# Poniku

Poni hitam kecil di bagian atas layar Windows. Saat diam, poni menampilkan jam, lagu yang sedang diputar, baris lirik, atau hitung mundur Pomodoro. Arahkan kursor ke poni, poni akan melebar dengan animasi pegas: jam dan baterai di atas, halaman di tengah, dan titik halaman di bawah. Geser roda mouse atau tekan panah kiri dan kanan untuk berpindah halaman.

![Poni saat lagu diputar](docs/poni-lirik.png)

![Musik dan lirik](docs/musik.png)

Saat lagu berganti, poni sebentar menampilkan judul lagu yang baru.

![Lagu baru](docs/lagu-baru.png)

## Unduh

Buka halaman [Releases](https://github.com/Rianfirnanda/poniku/releases/latest), lalu pilih salah satu:

| Berkas | Untuk |
| --- | --- |
| `Poniku_1.1.0_x64-setup.exe` | Pemasang biasa. Disarankan. Tidak butuh hak admin, muncul di menu Start, dan bisa dihapus dari Pengaturan Windows. |
| `Poniku_1.1.0_x64_portable.exe` | Versi tanpa instal. Cukup klik dua kali (butuh WebView2, yang sudah ada di Windows 11). |

Syarat: Windows 10 (versi 1809 ke atas) atau Windows 11, 64-bit. WebView2 sudah ada di Windows 11. Di Windows 10, pemasang akan mengunduhnya sendiri bila belum ada.

> Poniku belum ditandatangani sertifikat berbayar, jadi Windows SmartScreen bisa menampilkan peringatan "Windows protected your PC". Klik **More info**, lalu **Run anyway**. Kode sumbernya terbuka di repositori ini.

## Fitur

**Musik dan lirik.** Membaca lagu dari Spotify, YouTube di browser, Media Player, dan pemutar lain yang terhubung ke kontrol media Windows. Ada sampul album, tombol putar/jeda/lewati, penggeser posisi lagu dengan sisa waktu, serta lirik yang berjalan di samping pemutar. Warna sampul memancar lembut dari dasar poni.

**Widget.** Ringkasan cuaca dan waktu sholat berikutnya, minggu ini beserta tanda acara, dan sisa tugas hari ini. Klik kartunya untuk membuka halaman lengkap.

![Widget](docs/widget.png)

**Tanya AI dan terjemahan.** Muncul sebagai kapsul melayang di bawah poni. Ditenagai Google Gemini, memakai kunci API milik Anda sendiri (gratis). Jawaban berformat rapi dan percakapan bisa dilanjutkan. Mode Terjemah mendukung 20 bahasa.

**Kalkulator dan kurs.** Ketik `25*4+10`, `12% dari 350000`, atau `100 usd ke idr`. Hasilnya langsung muncul saat Anda mengetik, tanpa kunci AI.

![Tanya](docs/tanya.png)

**Hari ini.** Daftar tugas, Pomodoro (fokus dan istirahat), serta penghitung minum air yang kembali ke nol setiap hari.

![Hari ini](docs/hari-ini.png)

**Kalender.** Menampilkan acara Google Calendar, Outlook, atau iCloud lewat alamat iCal rahasia.

![Kalender](docs/kalender.png)

**Waktu sholat dan cuaca.** Dihitung di laptop dari posisi matahari, dengan metode Kemenag RI sebagai bawaan (tersedia juga MWL, ISNA, Umm al-Qura, dan lainnya). Ada pengingat saat masuk waktu sholat dan prakiraan cuaca per jam.

![Sholat](docs/sholat.png)

**Alat.**
- Riwayat clipboard: 25 teks terakhir, hanya disimpan di memori. Isi dari pengelola kata sandi dilewati.
- Shelf: seret berkas ke poni untuk disimpan sementara. Klik untuk membuka, atau tampilkan di foldernya.
- Teks dari layar (OCR): pilih area di layar, teksnya langsung tersalin. Dibaca oleh Windows, tanpa internet.

**Lainnya.** Tiga tema (macOS, Hitam, dan Warna sampul yang mengikuti warna album), delapan warna aksen, sembunyi otomatis saat aplikasi layar penuh, ikon di system tray, dan berjalan otomatis saat Windows menyala.

![Pengaturan](docs/pengaturan.png)

## Pintasan

| Tombol | Aksi |
| --- | --- |
| `Ctrl + Alt + Spasi` | Buka Tanya AI dari mana saja |
| `Ctrl + Alt + O` | Salin teks dari layar |
| `Esc` | Tutup poni |
| `Kiri` / `Kanan` | Pindah halaman |
| Roda mouse di atas poni | Pindah halaman |

Bila sebuah kombinasi sudah dipakai aplikasi lain, Poniku otomatis memakai cadangannya (`Ctrl + Alt + A` untuk Tanya, `Ctrl + Shift + O` untuk OCR). Pintasan yang aktif bisa dilihat di Pengaturan > Pintasan.

## Menghubungkan Gemini

1. Buka [Google AI Studio](https://aistudio.google.com/apikey) dan masuk dengan akun Google.
2. Klik **Create API key**, lalu salin kuncinya.
3. Klik kanan ikon Poniku di system tray, pilih **Pengaturan Poniku**, buka **Tanya AI**, tempel kuncinya, lalu klik **Simpan**.

Kunci disimpan terenkripsi dengan Windows DPAPI, sehingga hanya bisa dibuka oleh akun Windows Anda.

## Privasi

Poniku tidak memakai akun, tidak mengirim data pemakaian, dan tidak memasang pelacak. Semua data (tugas, pengaturan, isi Shelf) tersimpan di `%APPDATA%\com.poniku.app`. Koneksi keluar hanya ke layanan berikut, dan hanya saat fiturnya dipakai:

| Layanan | Untuk |
| --- | --- |
| [LRCLIB](https://lrclib.net) | Lirik lagu |
| [MET Norway](https://api.met.no) | Cuaca (CC BY 4.0) |
| [Open-Meteo](https://open-meteo.com) | Pencarian nama kota |
| [ExchangeRate-API](https://www.exchangerate-api.com), [Frankfurter](https://frankfurter.dev) | Kurs mata uang |
| [Google Gemini](https://ai.google.dev) | Tanya AI dan terjemahan, dengan kunci Anda |
| Alamat iCal Anda | Kalender |

## Membangun dari kode sumber

Yang dibutuhkan: Node.js 20+, Rust stable (MSVC), dan Visual Studio Build Tools dengan komponen "Desktop development with C++".

```bash
npm install
npm run tauri dev      # mode pengembangan
npm run tauri build    # membuat installer di src-tauri/target/release/bundle/nsis
npm test               # uji logika (waktu sholat, kalkulator, lirik, dll.)
npm run check          # pemeriksaan tipe
```

Dibuat dengan [Tauri 2](https://tauri.app), [Svelte 5](https://svelte.dev), dan Rust. Ikon dari [Lucide](https://lucide.dev), huruf [Inter](https://rsms.me/inter/).

## Lisensi

[MIT](LICENSE)
