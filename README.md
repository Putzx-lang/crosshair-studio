# Crosshair Studio

Overlay crosshair untuk Windows, ditulis dengan Rust. Semua crosshair berasal dari **SVG** —
tidak ada file PNG yang dipakai atau dibuat. Kamu bisa memakai template bawaan, memuat file
`.svg` sendiri, atau menulis/menempel kode SVG langsung di aplikasi.

## Download

Unduh `crosshair-studio.exe` terbaru di halaman
[Releases](https://github.com/Putzx-lang/crosshair-studio/releases/latest).
Tidak perlu instalasi — cukup jalankan file `.exe`-nya.

## Fitur

- Overlay tanpa dekorasi dengan kanvas alpha transparan, selalu di atas jendela lain,
  dan bisa ditembus klik. Hanya bentuk SVG crosshair yang dirender.
- Panel dibagi menjadi tab **Crosshair**, **Atur**, dan **Pengaturan**, tanpa halaman
  pengaturan panjang yang perlu di-scroll.
- Posisi crosshair diatur lewat offset X/Y, tombol panah, atau drag overlay langsung
  (mode "Atur posisi").
- Ukuran dan opasitas bisa diubah kapan saja, langsung terlihat.
- Tema gelap berlapis dan tema terang tersedia, dengan pilihan yang tersimpan otomatis.
- 8 template SVG bawaan, dirender ulang setiap ada perubahan.
- Editor SVG dalam dialog + tombol muat/simpan file `.svg`; SVG yang tidak valid tidak
  mengganti crosshair yang sedang dipakai.
- Pengaturan (SVG, ukuran, opasitas, offset) tersimpan otomatis.
- Tombol X menyembunyikan panel ke system tray; crosshair tetap berjalan. Klik ikon tray
  untuk membuka panel, tampilkan/sembunyikan crosshair, atau keluar sepenuhnya.
- Installer per pengguna tersedia di tab Pengaturan. Installer membuat shortcut Start Menu
  dan entri uninstall tanpa hak administrator; pengaturan tetap disimpan saat uninstall
  kecuali kamu memilih untuk menghapusnya.
- Ikon aplikasi berbasis SVG dipakai pada jendela, tray, shortcut, dan executable bila
  resource compiler Windows tersedia.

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

1. Pada tab **Crosshair**, pilih template, muat file SVG, atau buka editor untuk menempelkan
   kode SVG.
2. Pada tab **Atur**, sesuaikan ukuran, opasitas, dan posisi. Aktifkan **Atur posisi (F8)**
   untuk menyeret crosshair; Esc atau F8 menguncinya.
3. F7 menampilkan atau menyembunyikan crosshair. Menutup panel menyimpannya di system tray.
4. Buka tab **Pengaturan** untuk memilih tema, memasang aplikasi, uninstall, atau keluar
   sepenuhnya.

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
