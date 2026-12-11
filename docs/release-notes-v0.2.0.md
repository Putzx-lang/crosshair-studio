# Crosshair Studio v0.2.0

Pembaruan besar pertama. Panel dirombak total, ada mode latar belakang, installer di dalam aplikasi, dan icon aplikasi.

## Yang baru

- Panel 3 tab tanpa scroll: Crosshair (preview dan template), Atur (ukuran, opasitas, posisi), Pengaturan (install, hotkey, tema).
- Editor SVG sekarang lewat modal, jadi tampilan utama tetap bersih.
- Tombol X menyembunyikan panel. Crosshair tetap jalan di latar belakang, ada ikon tray untuk membuka panel lagi.
- Installer di dalam aplikasi (tab Pengaturan). Salin ke folder user, shortcut Start Menu, entri uninstall. Tanpa admin.
- Icon aplikasi untuk jendela, tray, shortcut, dan file exe.
- Tema gelap dan terang, tersimpan otomatis.
- Lebih ringan: backend wgpu dibuang, exe sekitar 7,5 MB.

## Perbaikan

- Garis abu 1px di atas crosshair hilang. Penyebabnya strip frame DWM 1px pada jendela transparan, sekarang dipotong lewat window region.
- Template Classic Green tidak lagi punya outline hitam tebal.

## Cara pakai

1. Unduh `crosshair-studio.exe` di bawah, atau unduh sekali lalu pilih "Install ke sistem" di tab Pengaturan.
2. Jalankan. Windows mungkin menampilkan peringatan SmartScreen karena file belum ditandatangani: klik **More info** lalu **Run anyway**.
3. F7 untuk tampil atau sembunyikan crosshair. F8 untuk mode atur posisi.
4. Menutup panel tidak mematikan aplikasi. Klik ikon tray untuk membuka lagi, atau pilih Keluar dari menu tray.

## Catatan

- Berfungsi di atas game mode borderless atau windowed. Exclusive fullscreen tidak bisa ditimpa jendela biasa.
- Teks di dalam SVG belum didukung, gunakan bentuk atau path.
