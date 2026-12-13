# Crosshair Studio v0.3.0

Rilis ini menambah profil per game, kode bagikan, pemilihan layar, autostart, cek pembaruan,
dan installer wizard. Ukuran exe naik sedikit menjadi sekitar 7,8 MB.

## Yang baru

- **Profil crosshair.** Setiap profil menyimpan bentuk, ukuran, opasitas, dan offset sendiri.
  Ganti profil dari dropdown atau tekan **F9**. Bisa duplikat, ganti nama, dan hapus.
- **Ganti warna cepat.** Pemilih warna untuk garis dan isi di tab Atur. SVG langsung diubah,
  tanpa perlu buka editor.
- **Bagikan setelan.** Setelan bisa disalin sebagai kode `cs1:...` dan ditempel di aplikasi
  lain lewat **Atur → Bagikan / tempel setelan**.
- **Pilih layar.** Crosshair bisa ditempatkan di monitor mana pun. Posisi dihitung dari
  koordinat fisik monitor, jadi tidak meleset di skala DPI 125%/150%. Ada tombol **Tengah**
  dan **Muat ulang**.
- **Mulai otomatis.** Opsi di tab Pengaturan untuk menjalankan aplikasi saat Windows menyala.
  Aplikasi mulai diam di tray, crosshair langsung aktif.
- **Cek pembaruan.** Membandingkan versi dengan rilis terbaru di GitHub memakai WinHTTP
  bawaan Windows. Berjalan di latar belakang, tidak memblokir panel, dan aman saat offline.
- **Installer wizard.** File `crosshair-studio-setup.exe` menyalin aplikasi ke folder pilihan,
  menawarkan shortcut Desktop/Start Menu, lalu bisa langsung menjalankan aplikasi. Tanpa admin.
- **Install ke folder sendiri.** Installer di tab Pengaturan sekarang juga mendukung folder
  pilihan dan shortcut Desktop.

## Perbaikan

- Panel sekarang dibuka di tengah layar, jadi bagian bawahnya tidak lagi tertutup taskbar.
- Tombol geser memakai label **Kiri/Kanan/Atas/Bawah** supaya tidak muncul sebagai kotak kosong.
- Tombol muat ulang layar memakai teks, bukan ikon yang tidak tersedia di font bawaan.
- Path instalasi yang panjang dipotong rapi dengan tooltip path lengkap.
- Status dan pesan cek pembaruan muncul di bar bawah.

## Kompatibilitas

- `config.json` versi lama tetap terbaca. Saat pertama dibuka, setelan yang ada otomatis
  menjadi profil pertama.
- Data profil, layar, dan pengaturan lain disimpan di `%APPDATA%\CrosshairStudio\config.json`.

## Cara pakai

1. Unduh `crosshair-studio-setup.exe` (installer) atau `crosshair-studio.exe` (portable).
2. Kalau Windows menampilkan SmartScreen: **More info → Run anyway**.
3. F7 menampilkan/menyembunyikan crosshair, F8 mode atur posisi, F9 ganti profil.
4. Menutup panel tidak mematikan aplikasi. Buka lagi lewat ikon tray.

## Catatan

- Berfungsi di atas game mode borderless atau windowed. Exclusive fullscreen tidak bisa
  ditimpa jendela biasa.
- Hotkey F7/F8/F9 masih tetap; belum bisa diubah dari panel.
- Teks di dalam SVG belum didukung, gunakan bentuk atau path.
