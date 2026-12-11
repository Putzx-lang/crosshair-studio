# Desain: Panel 3 Tab, Mode Latar Belakang, Installer, dan Icon

Tanggal: 2026-12-11
Status: disetujui untuk dieksekusi

Konsep ikon yang dipilih: A, ring scope dengan empat celah dan titik tengah.

## Kenapa

Panel sekarang tidak responsif. Saat jendela dilebarkan, galeri template tetap 4 kolom
sempit, editor SVG melar ke kanan dengan latar terang, dan bagian pengaturan terpotong
ke bawah. Pengguna harus scroll untuk hal-hal dasar, dan tampilannya terasa seperti dua
aplikasi yang ditempel. Pengguna meminta: minimalis, mudah dipahami saat pertama buka,
tanpa scroll, pindah tab untuk setting, plus crosshair tetap jalan saat jendela ditutup.

## Tujuan

- Panel 3 tab tanpa scroll: Crosshair, Atur, Pengaturan.
- Overlay crosshair memakai latar alpha transparan tanpa frame atau kotak tambahan.
- Tema gelap dan terang dengan aksen biru serta pilihan tema yang tersimpan.
- Crosshair tetap tampil saat jendela panel ditutup. Tombol X menyembunyikan panel, bukan
  minimize dan bukan keluar.
- Ikon tray dengan menu Buka panel, Tampilkan/Sembunyikan crosshair, Keluar.
- Installer di dalam aplikasi: exe portable bisa dipasang ke folder user, membuat shortcut
  Start Menu dan entri uninstall, tanpa admin.
- Icon aplikasi untuk jendela, tray, shortcut, dan file exe.
- Semringan mungkin: buang wgpu, kecilkan dependensi, optimasi rilis.

## Bukan tujuan

- Auto-start saat Windows menyala.
- Dukungan teks di dalam SVG.
- Auto update.
- Perbaikan positioning multi-monitor.
- Wizard pertama kali.

## Anti-tujuan

- Jendela yang mengharuskan scroll untuk setting utama.
- Installer yang membutuhkan admin atau UAC.
- Fitur dekoratif tanpa fungsi.
- Menambah dependensi besar yang tidak perlu.

## Batasan

- Windows 10/11 x64, Rust, MSVC Build Tools.
- Renderer OpenGL (glow). Backend wgpu/DX12 crash di Intel HD 520.
- Crosshair hanya dari SVG, tanpa file PNG di repo.
- Runtime C/C++ statis supaya exe jalan tanpa redistributable.
- Tanpa admin untuk install maupun uninstall.
- egui/eframe 0.38.

## Cara yang dipertimbangkan

### Tampilan panel

1. Satu alur vertikal. Semua setting dalam satu halaman. Ditolak: pengguna harus scroll.
2. Tiga tab. Setting dipisah per kebutuhan, sekali klik pindah. Dipilih.
3. Wizard 3 langkah. Ramah pemula, tetapi bertele-tele untuk pemakaian harian dan lebih
   banyak kode.

### Installer

1. Installer di dalam aplikasi. Satu file exe, tombol Install menyalin ke folder user,
   membuat shortcut dan entri uninstall. Dipilih: tanpa admin, satu unduhan, paling ringan.
2. Installer terpisah (Inno Setup). Dua file, butuh tool build tambahan.
3. MSI (WiX). Butuh admin, paling berat.

### Mode latar belakang

1. Tombol minimize. Ditolak pengguna.
2. Tray icon, X menyembunyikan panel, proses tetap hidup. Dipilih.
3. Proses background terpisah. Ditolak: dua overlay, dua hotkey, lebih rumit.

## Spesifikasi panel

- Ukuran awal 620 x 640, minimum 560 x 540, resizable.
- Header: nama aplikasi dan status singkat (contoh: "Crosshair aktif").
- Tab bar: tiga tombol besar, jelas, bisa dioperasikan keyboard.
- Garis status di bawah: pesan singkat dan hint hotkey.
- Tidak ada ScrollArea untuk ketiga tab. Isi harus muat di ukuran minimum.

### Tab Crosshair

- Preview crosshair besar (sekitar 120 px) di tengah.
- Nama template yang dipakai.
- Grid 8 template, 4 kolom pada lebar minimum, mengikuti lebar jendela.
- Tombol: Muat file SVG, Tempel SVG, Reset.
- "Tempel SVG" membuka modal editor. Tab ini tidak menampilkan editor permanen.

### Modal SVG

- Kotak editor monospace bertema gelap, sekitar 10 baris.
- Tombol: Muat file, Simpan file, Pakai, Batal.
- Escape menutup modal.
- SVG tidak valid menampilkan pesan error di dalam modal, aplikasi tetap hidup.

### Tab Atur

- Ukuran: slider 32 sampai 320 px dengan nilai numerik.
- Opasitas: slider 5 sampai 100 persen.
- Tombol besar "Atur posisi (F8)" sebagai toggle.
- Hint: drag crosshair di layar, Esc untuk mengunci.
- Empat tombol panah dan tombol Tengah.
- Offset X dan Y ditampilkan.
- Hint F7 untuk tampil/sembunyikan.

### Tab Pengaturan

- Toggle tema Gelap / Terang yang menyimpan pilihan secara otomatis.
- Kartu Install:
  - Belum terinstall: penjelasan singkat dan tombol "Install ke sistem".
  - Sudah terinstall: lokasi install dan tombol "Uninstall" dengan konfirmasi.
- Info hotkey F7 dan F8.
- Penjelasan bahwa menutup jendela tidak mematikan crosshair.
- Versi aplikasi.
- Tombol "Keluar sepenuhnya".

## Perilaku jendela

- Saat tombol X ditekan: kirim CancelClose, sembunyikan root viewport, overlay tetap.
- Tray icon selalu ada selama proses hidup.
- Menu tray: Buka panel, Tampilkan crosshair (check item), Keluar.
- Klik kiri tray membuka panel.
- Single instance: named mutex. Instance kedua mengirim sinyal ke instance pertama supaya
  panel muncul, lalu keluar sendiri.
- Keluar: simpan config, tutup root dan overlay, keluar dari event loop.
- Buka dari Start Menu saat sudah berjalan memunculkan panel yang sama, bukan instance baru.

## Installer

- Lokasi: `%LOCALAPPDATA%\Programs\Crosshair Studio\Crosshair Studio.exe`.
- Shortcut: `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Crosshair Studio.lnk`.
- Registry uninstall: `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\CrosshairStudio`
  dengan DisplayName, DisplayVersion, Publisher, DisplayIcon, InstallLocation,
  UninstallString, NoModify, NoRepair.
- Install: salin exe yang sedang jalan ke lokasi tujuan, buat shortcut, tulis registry.
- Uninstall: hapus shortcut dan registry, lalu jadwalkan penghapusan exe dan folder setelah
  proses keluar.
- Tidak ada admin, tidak ada service, tidak ada auto-start.
- Jika aplikasi dijalankan dari lokasi install, tombol Install berubah menjadi status
  terinstall dan tombol Uninstall.

### Kontrak uninstall

- `UninstallString` menjalankan exe yang sama dengan argumen `--uninstall`.
- Jika ada instance yang sedang berjalan, instance itu yang menampilkan konfirmasi uninstall.
  Proses baru hanya mengirim sinyal lalu keluar. Ini mencegah bug "uninstall dari Settings
  tidak melakukan apa-apa".
- Konfirmasi uninstall selalu tampil sebelum file dihapus. Tidak ada uninstall senyap.
- Pengaturan pengguna (`config.json`) disimpan secara default. Konfirmasi menyediakan
  checkbox "Hapus juga pengaturan saya" yang defaultnya tidak dicentang.
- Aplikasi menutup diri, lalu menghapus exe dan folder lewat proses tertunda.

### Deteksi status dan upgrade

- Status terinstall dideteksi dari keberadaan exe dan entri registry, bukan hanya dari
  lokasi exe yang sedang berjalan.
- Kasus A, exe berjalan dari folder install: tampilkan "Terinstall" dan tombol Uninstall.
- Kasus B, exe portable berjalan sementara salinan install ada: tampilkan "Sudah terinstall",
  tombol "Perbarui install" (menyalin exe portable ini menimpa salinan install), dan Uninstall.
- Kasus C, belum ada salinan install: tampilkan "Install ke sistem".
- Setelah install berhasil, aplikasi yang sedang berjalan tetap dipakai. Status berubah dan
  pengguna diberi tahu untuk membuka dari Start Menu pada pemakaian berikutnya.

## Icon

- Sumber: `assets/icon.svg` (SVG).
- Dibutuhkan ukuran 16, 24, 32, 48, 64, 128, 256.
- Runtime: jendela panel dan tray memakai hasil raster dari SVG.
- File exe: build script merender SVG menjadi ICO, lalu mengompilasi resource dengan
  `llvm-rc` (Android NDK) atau `rc.exe` jika ada. Jika tidak ditemukan, build tetap jalan
  tanpa icon exe dan menampilkan peringatan.
- Konsep yang diajukan (menunggu pilihan pengguna):
  - A. Ring scope dengan empat celah dan titik tengah. Paling jelas di 16 px.
  - B. Huruf C yang dibentuk dari garis crosshair.
  - C. Logo chevron yang sudah ada di template.

## Ringan

- eframe tanpa default features: glow, default_fonts, accesskit, clipboard, winit/default.
- Buang wgpu dari build.
- resvg tanpa default features (tanpa text, font, raster images, svgz).
- Profil rilis: lto, codegen-units 1, strip, opt-level s.
- Target exe di bawah 10 MB dan memori di bawah 120 MB.

## Struktur kode

- `src/main.rs`: single instance, opsi viewport, renderer glow.
- `src/app.rs`: state dan orkestrasi.
- `src/ui.rs`: panel, tab, modal, styling.
- `src/tray.rs`: tray icon dan menu.
- `src/install.rs`: install, uninstall, deteksi status.
- `src/icon.rs`: rasterisasi icon SVG untuk jendela dan tray.
- `src/instance.rs`: mutex dan event single instance.
- `build.rs`: icon exe dan resource.

## Risiko

- tray-icon 0.28 dengan event loop eframe perlu diuji lebih dulu. Jika gagal, fallback ke
  Shell_NotifyIcon langsung lewat windows-sys.
- Perilaku CancelClose dan Visible di eframe 0.38 perlu diuji.
- llvm-rc bergantung pada Android NDK di mesin ini. Build tanpa icon exe tetap valid.
- Menghapus fitur text resvg membuat SVG berisi teks tidak dirender. Sudah terdokumentasi.

## Dial desain

Reading this as: alat overlay game untuk pemain, dengan permukaan bertingkat yang tenang,
aksen biru terkontrol, dial ENERGY 1 / RHYTHM 1 / MOTION 1.

## Alasan keputusan

- Tema gelap dan terang: panel tetap terbaca di kondisi cahaya yang berbeda.
- Aksen biru untuk state aktif dan aksi utama; merah untuk error dan aksi destruktif.
- Tiga tab: permintaan pengguna, menghindari scroll.
- Tanpa animasi: mengurangi distraksi dan menjaga aplikasi ringan.
- Installer per-user: tanpa admin, satu file, paling sedikit langkah.
- Tray: satu-satunya cara masuk akal untuk crosshair tetap jalan saat panel ditutup.

## Yang diserahkan ke builder

- Nilai spacing, radius, dan warna tepatnya.
- Susunan tombol panah.
- Teks pesan error dan status.
- Posisi awal jendela di layar.
