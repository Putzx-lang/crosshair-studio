# Crosshair Studio v0.1.0

Rilis pertama. Overlay crosshair berbasis **SVG** untuk Windows — tanpa file PNG.

## Yang ada di versi ini

- Overlay transparan, selalu di atas jendela lain, dan bisa ditembus klik.
- 8 template SVG bawaan + editor SVG di dalam aplikasi.
- Bisa **memuat file `.svg`** sendiri atau menempel kode SVG.
- Atur **ukuran**, **opasitas**, dan **posisi** crosshair:
  - drag overlay langsung,
  - tombol panah (1 px, Shift = 10 px),
  - offset X/Y manual,
  - tombol "Tengah".
- Posisi dikunci agar crosshair tidak bisa hilang keluar layar.
- Hotkey global: **F7** tampilkan/sembunyikan overlay, **F8** mode atur posisi.
- SVG rusak tidak mematikan aplikasi (ada pengaman render).
- Pengaturan tersimpan otomatis.

## Cara pakai

1. Unduh `crosshair-studio.exe` di bawah.
2. Jalankan (tidak perlu install).
3. Windows mungkin menampilkan peringatan SmartScreen karena file belum ditandatangani:
   klik **More info** → **Run anyway**.
4. Pilih template / tempel SVG, lalu atur posisi.

## Catatan

- Berfungsi di atas game dengan mode **borderless/windowed**. Exclusive fullscreen
  tidak bisa ditimpa oleh jendela biasa (batasan Windows).
- Teks di dalam SVG belum didukung; gunakan bentuk/path.
