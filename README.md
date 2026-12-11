# Crosshair Studio

Overlay crosshair untuk Windows, ditulis dengan Rust. Semua crosshair berasal dari **SVG** —
tidak ada file PNG yang dipakai atau dibuat. Kamu bisa memakai template bawaan, memuat file
`.svg` sendiri, atau menulis/menempel kode SVG langsung di aplikasi.

## Download

Unduh `crosshair-studio.exe` terbaru di halaman
[Releases](https://github.com/Putzx-lang/crosshair-studio/releases/latest).
Tidak perlu instalasi — cukup jalankan file `.exe`-nya.

## Fitur

- Overlay transparan yang selalu di atas jendela lain dan bisa ditembus klik.
- Posisi crosshair diatur bebas: masukkan offset X/Y, tombol panah, atau drag overlay langsung
  (mode "Atur posisi").
- Ukuran dan opasitas bisa diubah kapan saja, langsung terlihat.
- 8 template SVG bawaan, dirender ulang setiap ada perubahan.
- Editor SVG bawaan aplikasi + tombol muat/simpan file `.svg`.
- Pengaturan (SVG, ukuran, opasitas, offset) tersimpan otomatis.

## Menjalankan

Prasyarat: Rust (rustup), MSVC Build Tools, dan Windows SDK import libraries.

Cara termudah:

```powershell
.\build.ps1 dev     # build debug
.\build.ps1         # build rilis
```

Skrip itu otomatis menyiapkan compiler MSVC dan library Windows SDK, jadi tidak perlu
membuka "Developer PowerShell for VS". Hasil rilis: `target\release\crosshair-studio.exe`.

Kalau memakai `cargo` langsung, pastikan environment build MSVC + SDK sudah aktif
(misalnya dari Developer PowerShell for VS), lalu:

```powershell
cargo run
cargo build --release
```

## Cara pakai

1. Pilih template di galeri, atau tempel kode SVG di kotak editor, atau klik
   **Muat file SVG...**.
2. Atur **Ukuran** dan **Opasitas**.
3. Aktifkan **Atur posisi (drag di overlay)**, lalu drag overlay ke tempat yang diinginkan.
   Panah = geser 1 px, Shift + Panah = 10 px. Matikan lagi untuk mengunci posisi.
4. Centang/hilangkan **Tampilkan overlay** untuk menyembunyikan crosshair tanpa menutup aplikasi.

Hotkey global (bisa dipakai walau panel sedang tidak fokus):

- **F7** = tampilkan/sembunyikan overlay.
- **F8** = nyalakan/matikan mode atur posisi.

Pengaturan tersimpan di:

```
%APPDATA%\CrosshairStudio\config.json
```

## Template bawaan

File SVG ada di `assets/templates/` dan disertakan ke dalam binary saat build
(`include_str!`). Menambah template = tambahkan file SVG baru, daftarkan di
`src/templates.rs`.

## Catatan

- Overlay berfungsi di atas game dengan mode **borderless/windowed**. Game dengan
  *exclusive fullscreen* tidak bisa ditimpa oleh jendela biasa — ini batasan Windows,
  bukan bug aplikasi.
- Teks di dalam SVG (`<text>`) belum didukung karena font resolver tidak dimuat.
  Gunakan bentuk/path untuk crosshair.
- Beberapa game dengan anti-cheat ketat dapat menandai aplikasi overlay apa pun.
  Gunakan dengan risiko sendiri.
- Hotkey F7/F8 bersifat global; kalau game memakai tombol yang sama, ganti pengaturan
  hotkey di kode (`src/app.rs`, fungsi `setup_hotkeys`).
