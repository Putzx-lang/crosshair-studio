# Katalog Fitur Crosshair Studio

Dokumen ini merangkum fitur yang direncanakan dan sudah tercatat, beserta status
implementasinya. Versi terakhir yang memuat semuanya: **v0.3.0** (13 Desember 2026).

## 1. Profil dan preset cepat

- Profil crosshair per game, dipilih dari dropdown di tab **Crosshair**.
- Satu profil menyimpan bentuk SVG, ukuran, opasitas, dan offset X/Y sekaligus.
- Profil bisa dibuat (duplikat profil aktif), diganti nama, dan dihapus. Minimal satu
  profil harus tersisa.
- **Shift+F9** berpindah ke profil berikutnya tanpa membuka panel.
- Profil disimpan di `config.json` (`profiles`, `active_profile`); perubahan otomatis
  masuk ke profil aktif.
- Implementasi: `Profile` di `src/config.rs`, UI profil di `src/app.rs`.

## 2. Kustomisasi SVG instan

- **Color override.** Pemilih warna untuk garis (`stroke`) dan isi (`fill`) di tab
  **Atur**. Warna ditulis ulang langsung ke teks SVG, tanpa membuka editor kode.
  Nilai `none`, `transparent`, `currentColor`, dan `url(...)` tidak diubah.
  Implementasi: `src/svg_ops.rs`.
- **Kode bagikan.** Setelan bisa disalin sebagai kode `cs1:...` (Base64 dari JSON berisi
  SVG, ukuran, opasitas, offset) lalu ditempel di aplikasi lain lewat
  **Atur → Bagikan / tempel setelan**. Tidak ada data pribadi di dalam kode.
  Implementasi: `src/share.rs`.

## 3. Monitor ganda dan DPI scaling

- Pemilih monitor target di tab **Atur**, lengkap dengan nama, resolusi, dan skala DPI.
- Tombol **Tengah** menghitung ulang titik tengah memakai koordinat fisik monitor,
  sehingga overlay tidak bergeser di skala Windows 125%/150%.
- Tombol **Muat ulang** memindai daftar layar lagi (misalnya setelah mencolok monitor
  baru).
- Implementasi: `src/monitor.rs` (EnumDisplayMonitors + GetDpiForMonitor), penempatan
  overlay di `src/app.rs`.

## 4. Autostart dan cek pembaruan

- **Mulai otomatis.** Toggle di tab **Pengaturan** menulis satu entri
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` bernama `CrosshairStudio` dengan
  argumen `--background`. Tanpa hak admin. Aplikasi mulai diam di tray dan crosshair
  langsung aktif. Panel hanya disembunyikan saat tray berhasil dibuat.
  Implementasi: `src/autostart.rs`.
- **Cek pembaruan.** Tombol di tab **Pengaturan** membandingkan versi aplikasi dengan
  rilis terbaru GitHub memakai WinHTTP bawaan Windows, berjalan di latar belakang.
  Saat offline, pemeriksaan gagal dengan tenang. Kalau ada versi baru, panel menampilkan
  tautan ke halaman rilis. Implementasi: `src/update.rs`.

## 5. Installer dan paket portable

- Dua file rilis memakai binary yang sama: `crosshair-studio.exe` (portable) dan
  `crosshair-studio-setup.exe` (wizard).
- Wizard aktif lewat flag `--setup` atau nama file `crosshair-studio-setup`.
- Wizard menyalin aplikasi ke folder pilihan (default
  `%LOCALAPPDATA%\Programs\Crosshair Studio`), menawarkan shortcut Start Menu dan Desktop,
  lalu bisa langsung menjalankan aplikasi. Tanpa download tambahan dan tanpa admin.
- Installer di tab **Pengaturan** juga mendukung folder pilihan dan shortcut Desktop,
  plus tombol update install dan uninstall. Uninstall menyimpan pengaturan kecuali
  pengguna memilih menghapusnya.
- Implementasi: `src/setup.rs`, `src/install.rs`.

## Hotkey global

| Tombol | Fungsi |
| --- | --- |
| Shift+F7 | Tampilkan / sembunyikan overlay. |
| Shift+F8 | Nyalakan / matikan mode atur posisi. |
| Shift+F9 | Ganti ke profil crosshair berikutnya. |

Kombinasi Shift dipakai supaya tidak bentrok dengan tombol F7/F8/F9 milik game. Hotkey
masih tetap (belum bisa diubah dari panel). Kalau masih bentrok, ubah di `src/app.rs`,
fungsi `setup_hotkeys`. Kalau game berjalan sebagai administrator, jalankan aplikasi dengan
tingkat hak yang sama agar hotkey tetap diterima.

## Penyimpanan dan flag CLI

- Pengaturan: `%APPDATA%\CrosshairStudio\config.json` (SVG aktif, profil, ukuran,
  opasitas, offset, tema, monitor).
- `--setup` membuka wizard instalasi.
- `--background` menjalankan aplikasi dengan panel tersembunyi.
- `--uninstall` membuka alur uninstall.
- `--check-update` dan `--list-monitors` membantu pengecekan manual (hanya terlihat di
  build debug karena build rilis tidak punya konsol).

## Audit README yang sudah diterapkan

1. Panduan SmartScreen ada di bagian **Download** (More info → Run anyway).
2. Screenshot tersedia di `docs/screenshots/` (masih placeholder, siap diganti).
3. Spesifikasi sistem dicantumkan: Windows 10/11 64-bit, sekitar 7,8 MB, tanpa WebView2.
4. Hotkey disinkronkan: Shift+F7/Shift+F8/Shift+F9 terdokumentasi, dan catatan bahwa
   hotkey belum bisa diubah dari panel (bukan lewat tab Pengaturan).
5. Tautan langsung ke halaman Releases dan bagian lisensi MIT ditambahkan.

## Catatan proyek

Aplikasi ini dikembangkan dengan bantuan AI. Bug dan kekurangan masih mungkin ada; laporan
bisa dikirim lewat Issues di repositori.

## Riwayat rilis

- **v0.3.1** — hotkey dipindah ke Shift+F7/Shift+F8/Shift+F9 supaya tidak bentrok dengan
  game, screenshot dan logo asli di README, catatan AI dan bug.
- **v0.3.0** — profil, color override, kode bagikan, pemilih monitor + DPI, autostart,
  cek pembaruan, wizard installer. Catatan rilis: `docs/release-notes-v0.3.0.md`.
