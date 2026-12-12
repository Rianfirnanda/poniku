<p align="center">
  <img src="src/assets/icon.svg" width="128" alt="Logo Cilukba: wajah kecil mengintip dari balik poni">
</p>

<h1 align="center">Cilukba</h1>

Cilukba! Poni hitam kecil di bagian atas layar Windows yang bersembunyi lalu muncul saat Anda menyentuhnya. (Dulu bernama Poniku.) Saat diam, poni menampilkan jam, lagu yang sedang diputar, baris lirik, atau hitung mundur Pomodoro. Arahkan kursor ke poni, poni akan melebar dengan animasi pegas: jam dan baterai di atas, halaman di tengah, dan titik halaman di bawah. Geser dua jari di touchpad, putar roda mouse, tekan panah kiri dan kanan, atau klik tombol panah di bagian bawah untuk berpindah halaman. Setiap halaman punya warna khasnya sendiri.

**Tidak menghalangi.** Saat ada jendela di bawahnya (misalnya tab Chrome), poni menyingkir jadi garis tipis dan klik Anda tembus ke tab. Tahan kursor sebentar di tepi atas layar untuk memunculkannya. Posisinya juga bisa digeser: tahan bagian atas poni lalu seret ke kiri atau kanan, dan klik dua kali untuk kembali ke tengah.

### Tema poni

Pilih tokoh yang tinggal di poni: laba-laba merah yang bergelantungan di benang, kucing oranye yang berpegangan di tepi poni, kelelawar yang tidur terbalik, robot kecil yang menggantung dengan satu tangan, atau hantu yang mengintip dari balik poni. Semua tokoh digambar khusus untuk Cilukba.

![Tema poni: laba-laba, kucing, kelelawar, robot, hantu](docs/tema.png)

Tokohnya hidup dan bisa diajak bermain:
- **Klik** untuk menyapa. Tokoh membalas dengan balon kata dan ekspresi baru.
- **Seret** untuk menariknya, lalu lepaskan. Tokoh akan berayun seperti bandul. Benang laba-laba bisa ditarik memanjang.
- **Klik kanan** untuk berganti ke tokoh berikutnya, atau pakai tombol wajah tersenyum di bagian atas poni yang terbuka.
- Tokoh ikut terayun saat poni melebar, melirik ke arah kursor, berkedip, dan menari saat musik diputar. Hantu malu bila didekati, dan kelelawar tidur di siang hari lalu bangun di malam hari.

Tema bisa dipilih di Pengaturan > Tampilan > Tema poni, lengkap dengan pratinjau yang bergerak.

Tema bawaannya adalah sepasang mata kecil di dalam poni. Mata ini berkedip, melirik ke arah kursor, tersenyum saat ada kabar baik, mengedip, dan berbinar saat Anda berfoto di Cermin. Saat musik diputar ia ikut bergoyang, saat Pomodoro atau timer berjalan ia terlihat fokus, dan lewat jam 11 malam ia mulai mengantuk.

![Mata di poni: biasa, senang, mengedip, berbinar](docs/mata.png)

### Ekspresi dan emosi

Poni punya perasaan. Mata dan tokohnya berubah mengikuti apa yang terjadi:
- **Senang** saat charger dicolok atau AI selesai menjawab.
- **Kaget** saat baterai turun di bawah 20%, lalu **sedih** selama baterai masih lemah dan belum diisi.
- **Marah** dengan alis turun bila poni dicolek lima kali beruntun, lalu **pusing** dengan mata berputar bila terus dicolek atau tokohnya dilempar terlalu keras.
- **Bingung** saat AI gagal menjawab, **bosan** bila mouse tidak bergerak beberapa menit, dan **mengantuk** lewat jam 11 malam.

Bentuk mata bisa diganti di Pengaturan > Tampilan > Bentuk mata: Kapsul, Bulat, Anime (berkilau, mengikuti warna aksen), Titik, atau Garis. Semua ekspresi tetap berlaku di setiap bentuk.

![Bentuk mata dan ekspresi: bulat, anime, marah, pusing, sedih, bingung, titik, garis](docs/ekspresi.png)

### Mode terang, bahasa, dan huruf

- **Mode terang dan gelap.** Pilih Gelap, Terang, atau Ikuti Windows. Poni yang tertutup tetap hitam agar menyatu dengan tepi layar, dan berubah terang saat dibuka.
- **Bahasa Indonesia atau English.** Seluruh tampilan poni dan Pengaturan ikut berganti, termasuk nama hari, bulan, dan waktu sholat.
- **Pilihan huruf.** Inter, Segoe UI, Nunito (bulat), Space Grotesk, Georgia, atau Cascadia Mono.

![Mode terang dalam bahasa Inggris](docs/mode-terang.png)

![Poni saat lagu diputar](docs/poni-lirik.png)

![Musik dan lirik](docs/musik.png)

Saat lagu berganti, poni sebentar menampilkan judul lagu yang baru.

![Lagu baru](docs/lagu-baru.png)

## Unduh

Buka halaman [Releases](https://github.com/Rianfirnanda/cilukba/releases/latest), lalu pilih salah satu:

| Berkas | Untuk |
| --- | --- |
| `Cilukba_1.7.7_x64-setup.exe` | Pemasang biasa. Disarankan. Tidak butuh hak admin, muncul di menu Start, dan bisa dihapus dari Pengaturan Windows. |
| `Cilukba_1.7.7_x64_portable.exe` | Versi tanpa instal. Cukup klik dua kali (butuh WebView2, yang sudah ada di Windows 11). |

**Sudah memakai Poniku?** Cukup jalankan pemasang Cilukba. Poniku lama dicopot otomatis, sedangkan pengaturan dan data Anda tetap ada.

Syarat: Windows 10 (versi 1809 ke atas) atau Windows 11, 64-bit. WebView2 sudah ada di Windows 11. Di Windows 10, pemasang akan mengunduhnya sendiri bila belum ada.

> Cilukba belum ditandatangani sertifikat berbayar, jadi Windows SmartScreen bisa menampilkan peringatan "Windows protected your PC". Klik **More info**, lalu **Run anyway**. Kode sumbernya terbuka di repositori ini.

## Fitur

**Notifikasi dari poni.** Pesan WhatsApp, email, dan notifikasi Windows lainnya muncul dari poni dengan tombol untuk membuka aplikasinya. Isi pesan bisa disembunyikan saat layar dilihat orang lain. Ada juga kabar unduhan selesai, pengingat rapat 5 menit sebelumnya dengan tombol gabung (Zoom, Meet, Teams), peringatan baterai, dan pengingat istirahat mata.

![Notifikasi](docs/notifikasi.png)

**Panel Kontrol.** Volume, kecerahan, mikrofon, Wi-Fi, Bluetooth, dan layar tetap menyala dalam satu halaman, plus tangkap layar dan kunci layar. Setiap kali volume atau kecerahan berubah, poni menampilkan indikatornya.

![Panel Kontrol](docs/kontrol.png)

**Perekam dan teks langsung.** Rekam mikrofon, suara laptop (untuk rapat daring atau video), atau keduanya sekaligus. Ucapan langsung menjadi teks memakai kunci Gemini Anda. Rekaman disimpan di folder Musik\Cilukba beserta teksnya, dan tetap berjalan walaupun poni ditutup. Setelah rapat selesai direkam, AI membuat rangkuman dan daftar tugas yang bisa langsung dimasukkan ke Hari ini.

![Perekam](docs/rekam.png)

**Perbarui otomatis.** Cilukba memeriksa versi baru setiap menit. Begitu ada, Cilukba mengunduh dan memasangnya sendiri saat poni sedang tidak dipakai, lalu muncul lagi dalam beberapa detik. Tidak perlu persetujuan atau klik apa pun, dan pengaturan serta data tetap ada. Versi portable hanya memberi tahu.

**Tombol cepat.** Buka aplikasi, folder, berkas, dan situs favorit langsung dari poni. Cari nama aplikasinya, ketik alamat situs, atau seret berkas ke halaman itu.

**Pengingat.** Ketik `jam 3 kirim laporan`, `10 menit lagi angkat jemuran`, atau `besok jam 8 rapat` di daftar tugas, atau `ingatkan ...` di kolom Tanya. Poni muncul tepat waktu, dengan tombol tunda.

**Kirim ke HP.** Tekan ikon HP di Shelf, pindai kode QR dengan kamera HP, dan berkasnya terunduh. Cukup satu Wi-Fi, tanpa aplikasi tambahan dan tanpa lewat internet.

**Pantau internet.** Poni memberi tahu saat internet putus, tersambung lagi, atau sedang lambat.

**Musik dan lirik.** Membaca lagu dari Spotify, YouTube di browser, Media Player, dan pemutar lain yang terhubung ke kontrol media Windows. Ada sampul album, tombol putar/jeda/lewati, penggeser posisi lagu dengan sisa waktu, serta lirik yang berjalan di samping pemutar. Warna sampul memancar lembut dari dasar poni.

**Widget.** Ringkasan cuaca dan waktu sholat berikutnya, minggu ini beserta tanda acara, dan sisa tugas hari ini. Klik kartunya untuk membuka halaman lengkap.

![Widget](docs/widget.png)

**Tanya AI dan terjemahan.** Muncul sebagai kapsul melayang di bawah poni. Pilih otaknya sendiri: Google Gemini dengan kunci API gratis, atau langganan AI yang sudah terpasang di laptop, yaitu Claude Code atau Codex. Jawaban berformat rapi, percakapan bisa dilanjutkan, dan jawaban yang lama bisa dihentikan dengan tombol Stop. Mode Terjemah mendukung 20 bahasa.

**Kalkulator dan kurs.** Ketik `25*4+10`, `12% dari 350000`, atau `100 usd ke idr`. Hasilnya langsung muncul saat Anda mengetik, tanpa kunci AI.

![Tanya](docs/tanya.png)

**Hari ini.** Daftar tugas, Pomodoro (fokus dan istirahat), serta penghitung minum air yang kembali ke nol setiap hari.

![Hari ini](docs/hari-ini.png)

**Timer dan stopwatch.** Pilih 1 sampai 60 menit atau atur sendiri, lalu poni kecil menampilkan hitung mundurnya. Durasi bisa diganti atau ditambah semenit tanpa menghentikan timer. Stopwatch lengkap dengan pencatat putaran.

![Timer](docs/timer.png)

**Catatan.** Hingga delapan catatan tempel berwarna yang tersimpan otomatis. Bisa disalin dengan sekali klik.

![Catatan](docs/catatan.png)

**Kalender.** Menampilkan acara Google Calendar, Outlook, atau iCloud lewat alamat iCal rahasia.

![Kalender](docs/kalender.png)

**Waktu sholat dan cuaca.** Dihitung di laptop dari posisi matahari, dengan metode Kemenag RI sebagai bawaan (tersedia juga MWL, ISNA, Umm al-Qura, dan lainnya). Ada pengingat saat masuk waktu sholat dan prakiraan cuaca per jam.

![Sholat](docs/sholat.png)

**Sistem.** Pemakaian CPU, memori, dan ruang disk C:, kecepatan unduh dan unggah dengan grafik, tiga proses yang paling banyak memakai prosesor, serta berapa lama laptop sudah menyala.

![Sistem](docs/sistem.png)

**Hemat otomatis.** Saat laptop sibuk (prosesor di atas 85% selama beberapa detik) atau Penghemat Baterai Windows menyala, Cilukba mengalah: gerakan dikurangi, mata berhenti mengikuti kursor, dan pekerjaan latar dijarangkan. Setelah laptop lengang, semuanya kembali. Bisa dimatikan di Pengaturan.

**Cermin.** Kamera laptop tampil di dalam poni untuk berkaca sebelum rapat. Ada lampu cermin (bingkai putih terang yang menerangi wajah), tombol balik gambar, dan foto dengan hitung mundur 3 detik yang disimpan ke folder Gambar\Cilukba. Kamera langsung mati begitu poni ditutup atau Anda pindah halaman.

**Alat.**
- Riwayat clipboard: 25 teks terakhir, hanya disimpan di memori. Isi dari pengelola kata sandi dilewati.
- Shelf: seret berkas ke poni untuk disimpan sementara, lalu seret keluar ke folder, chat, atau email. Klik untuk membukanya.
- Teks dari layar (OCR): pilih area di layar, teksnya langsung tersalin. Dibaca oleh Windows, tanpa internet.
- Terjemahkan layar: pilih tulisan asing di layar, terjemahannya langsung muncul (memakai AI yang Anda pilih).

**Lainnya.** Mode terang dan gelap, bahasa Indonesia atau Inggris, enam pilihan huruf, lima bentuk mata, tiga tema (macOS, Hitam, dan Warna sampul yang mengikuti warna album), delapan warna aksen, enam tema tokoh (atau poni polos), halaman yang bisa disembunyikan, posisi yang bisa digeser, sembunyi otomatis saat menghalangi atau saat aplikasi layar penuh, ikon di system tray, dan berjalan otomatis saat Windows menyala.

![Pengaturan](docs/pengaturan.png)

## Pintasan

| Tombol | Aksi |
| --- | --- |
| `Ctrl + Alt + Spasi` | Buka Tanya AI dari mana saja |
| `Ctrl + Alt + O` | Salin teks dari layar |
| `Ctrl + Alt + T` | Terjemahkan teks di layar |
| `Ctrl + Alt + M` | Bisukan atau aktifkan mikrofon |
| `Ctrl + Alt + R` | Mulai atau berhenti merekam |
| `Esc` | Tutup poni |
| `Kiri` / `Kanan` | Pindah halaman |
| `1` sampai `9` | Lompat ke halaman ke-n |
| Klik tanggal di poni | Buka Kalender |
| Roda mouse di atas poni | Pindah halaman |

Bila sebuah kombinasi sudah dipakai aplikasi lain, Cilukba otomatis memakai cadangannya (misalnya `Ctrl + Alt + A` untuk Tanya, `Ctrl + Shift + O` untuk OCR). Pintasan yang aktif bisa dilihat di Pengaturan > Pintasan.

## Menghubungkan Gemini

1. Buka [Google AI Studio](https://aistudio.google.com/apikey) dan masuk dengan akun Google.
2. Klik **Create API key**, lalu salin kuncinya.
3. Klik kanan ikon Cilukba di system tray, pilih **Pengaturan Cilukba**, buka **Tanya AI**, tempel kuncinya, lalu klik **Simpan**.

Kunci disimpan terenkripsi dengan Windows DPAPI, sehingga hanya bisa dibuka oleh akun Windows Anda.

## Memakai Claude Code atau Codex

Bila Anda sudah berlangganan Claude atau ChatGPT dan programnya terpasang di laptop, Cilukba bisa memakainya tanpa kunci API.

1. Pasang dan masuk ke salah satunya lewat terminal:
   - Claude Code: `npm install -g @anthropic-ai/claude-code`, lalu jalankan `claude` dan masuk dengan akun Claude (butuh langganan Pro atau Max yang aktif).
   - Codex: `npm install -g @openai/codex`, lalu jalankan `codex` dan masuk dengan akun ChatGPT.
2. Buka Pengaturan Cilukba > Tanya AI, lalu pilih kartu **Claude Code** atau **Codex**. Cilukba mencari programnya sendiri dan menampilkan versinya.
3. Klik **Uji** untuk memastikan semuanya tersambung. Model bisa dipilih atau dikosongkan untuk memakai bawaan akun Anda.

Setiap pertanyaan dihitung ke kuota langganan Anda. Bila kuota habis atau tagihan belum dibayar, pesan dari penyedia ditampilkan apa adanya. Cilukba menjalankan program itu di folder kosong miliknya sendiri. Claude Code dijalankan dengan semua alatnya dimatikan, sehingga tidak bisa membuka berkas atau menjalankan perintah. Codex dijalankan dalam mode hanya-baca, sehingga tidak bisa mengubah berkas di laptop.

## Privasi

Cilukba tidak memakai akun, tidak mengirim data pemakaian, dan tidak memasang pelacak. Semua data (tugas, pengaturan, isi Shelf) tersimpan di `%APPDATA%\com.poniku.app`. Koneksi keluar hanya ke layanan berikut, dan hanya saat fiturnya dipakai:

| Layanan | Untuk |
| --- | --- |
| [LRCLIB](https://lrclib.net) | Lirik lagu |
| [MET Norway](https://api.met.no) | Cuaca (CC BY 4.0) |
| [Open-Meteo](https://open-meteo.com) | Pencarian nama kota |
| [ExchangeRate-API](https://www.exchangerate-api.com), [Frankfurter](https://frankfurter.dev) | Kurs mata uang |
| [Google Gemini](https://ai.google.dev) | Tanya AI dan terjemahan, dengan kunci Anda. Bila teks langsung di Perekam aktif, potongan suaranya juga dikirim ke sini |
| Claude Code atau Codex | Tanya AI dan terjemahan, lewat akun yang masuk di program itu (bila dipilih) |
| Alamat iCal Anda | Kalender |
| GitHub | Memeriksa dan mengunduh versi baru. Hanya pembaruan bertanda tangan resmi Cilukba yang dipasang |
| 1.1.1.1 (Cloudflare) dan 8.8.8.8 (Google) | Pantau internet: hanya mengetuk untuk melihat tersambung atau tidak, tanpa mengirim data. Bisa dimatikan di Pengaturan > Notifikasi |

Kirim ke HP tidak lewat internet: laptop melayani berkas itu sendiri di jaringan Wi-Fi Anda, hanya kepada yang punya kode QR-nya, dan berhenti saat kartunya ditutup atau setelah 10 menit.

Notifikasi Windows hanya dibaca untuk ditampilkan di poni; tidak disimpan dan tidak dikirim ke mana pun. Untuk tahu kapan ada notifikasi baru, Cilukba hanya melihat waktu ubah dan ukuran berkas database notifikasi Windows, tanpa membuka isinya. Gambar dari Cermin tidak pernah dikirim ke mana pun. Kamera hanya menyala selama halaman Cermin terbuka, dan foto hanya tersimpan bila Anda menekan tombol foto.

## Membangun dari kode sumber

Yang dibutuhkan: Node.js 20+, Rust stable (MSVC), dan Visual Studio Build Tools dengan komponen "Desktop development with C++".

```bash
npm install
npm run tauri dev      # mode pengembangan
npm run tauri build    # membuat installer di src-tauri/target/release/bundle/nsis
npm test               # uji logika (waktu sholat, kalkulator, lirik, dll.)
npm run check          # pemeriksaan tipe
npm run perf           # penjaga performa: poni yang diam tidak boleh meminta bingkai baru
powershell -File scripts/perf/ukur-siklus.ps1   # beban CPU nyata Cilukba yang sedang berjalan
node scripts/rilis.mjs # membuat berkas rilis bertanda tangan (butuh kunci pembaruan)
```

Rilis resmi dibangun GitHub Actions (alur kerja Rilis): dorong tag seperti `v1.7.3` yang sama dengan versi di `src-tauri/tauri.conf.json`, lalu semua uji dan penjaga performa dijalankan, pemasangnya dibangun dan ditandatangani, dan rilisnya terbit. Kunci pembaruan disimpan di GitHub Secrets (`TAURI_SIGNING_PRIVATE_KEY`), bukan di repositori.

Dibuat dengan [Tauri 2](https://tauri.app), [Svelte 5](https://svelte.dev), dan Rust. Ikon dari [Lucide](https://lucide.dev), huruf [Inter](https://rsms.me/inter/), [Nunito](https://fonts.google.com/specimen/Nunito), dan [Space Grotesk](https://fonts.google.com/specimen/Space+Grotesk).

## Lisensi

[MIT](LICENSE)
