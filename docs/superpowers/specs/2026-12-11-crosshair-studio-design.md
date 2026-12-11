# Crosshair Studio — Desain

Tanggal: 2026-12-11
Status: disetujui untuk dieksekusi (user meminta langsung dilanjutkan)

## Tujuan

Software crosshair untuk Windows dengan Rust. Crosshair sepenuhnya berasal dari SVG,
posisinya bebas diatur, user bisa memakai template bawaan, memuat file SVG, atau menulis
kode SVG sendiri. Tidak ada file PNG sama sekali.

## Sasaran

- Overlay transparan di atas desktop/aplikasi lain, selalu di atas, bisa click-through.
- Posisi crosshair bisa diatur (offset dari tengah layar, drag, tombol/panah).
- Perubahan SVG langsung terlihat; SVG tidak valid tidak merusak crosshair yang sedang aktif.
- Pengaturan tersimpan otomatis.

## Bukan sasaran

- Dukungan game exclusive fullscreen (batasan OS).
- Hotkey global, profil per-game, multi-monitor per-monitor offset (kandidat versi berikutnya).
- Rendering teks SVG dengan font sistem.

## Pendekatan yang dipertimbangkan

1. **egui/eframe dengan multi-viewport** — panel kontrol + overlay sebagai viewport terpisah.
   Ringkas, transparansi dan click-through didukung winit di Windows. Dipilih.
2. **Win32 layered window manual** (`UpdateLayeredWindow`) — paling terkontrol dan pasti
   transparan, tetapi butuh ~200-300 baris FFI, message loop sendiri, dan penanganan drag manual.
3. **Webview/HTML overlay** — render SVG native oleh browser, tetapi boros memori dan integrasi
   window overlay tetap harus ditangani.

Pilihan: **1**, karena kebutuhan utamanya rendering SVG + window overlay sederhana, dan egui
sudah menyediakan transparansi, always-on-top, click-through, serta UI panel sekaligus.

## Arsitektur

- `src/main.rs` — entry point eframe.
- `src/app.rs` — state aplikasi, panel kontrol, overlay viewport.
- `src/render.rs` — `resvg`/`usvg` merasterisasi SVG ke RGBA premultiplied (ukuran persegi,
  diskalakan agar muat dan dipusatkan). Tidak menulis file gambar.
- `src/templates.rs` — template SVG di-embed via `include_str!`.
- `src/config.rs` — simpan/muat JSON di `%APPDATA%\CrosshairStudio\config.json`.

## Keputusan teknis

- Render memakai `resvg` (CPU) ke tekstur egui; tekstur dirender ulang saat SVG, ukuran,
  atau skala DPI berubah. Opasitas diterapkan lewat tint tekstur.
- Ukuran jendela overlay = ukuran crosshair (persegi), posisi = tengah monitor + offset.
- Mode "Atur posisi" mematikan click-through sementara, menggambar border, dan memungkinkan
  drag + panah.
- Overlay viewport memakai `show_viewport_immediate` karena callback-nya bisa mengakses state
  aplikasi secara langsung.
- Pengaturan disimpan otomatis setelah 400 ms tanpa perubahan (debounce).

## Batasan yang diketahui

- Exclusive fullscreen tidak bisa ditimpa.
- `monitor_size` dipakai dari monitor panel; offset dihitung dari tengah monitor tersebut.
- Teks SVG belum dirender (tanpa font resolver).
