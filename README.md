# Crosshair Studio

Overlay crosshair ringan untuk Windows, ditulis dengan Rust. Semua bentuk crosshair berasal
dari **SVG** — tidak ada file PNG yang dipakai sebagai aset crosshair. Kamu bisa memakai
template bawaan, memuat file `.svg` sendiri, atau menulis/menempel kode SVG langsung di
aplikasi.

![Panel Crosshair](docs/screenshots/panel-crosshair.png)

## Download

Unduh dari halaman [Releases](https://github.com/Putzx-lang/crosshair-studio/releases/latest):

| File | Kegunaan |
| --- | --- |
| `crosshair-studio.exe` | Versi portable. Jalankan langsung, tanpa instalasi. |
| `crosshair-studio-setup.exe` | Installer wizard. Pilih folder, shortcut Desktop/Start Menu, lalu jalankan. |

Keduanya file mandiri: tidak butuh admin, tidak butuh WebView2, tidak butuh install runtime
tambahan.

- **Sistem:** Windows 10 atau Windows 11, 64-bit.
- **Ukuran:** sekitar 7,8 MB.
- **SmartScreen:** file belum ditandatangani digital. Kalau Windows menampilkan
  "Windows protected your PC", klik **More info** lalu **Run anyway**.

## Fitur

- Overlay tanpa dekorasi, kanvas alpha transparan, selalu di atas jendela lain, dan bisa
  ditembus klik. Hanya bentuk SVG yang dirender.
- Panel tiga tab tanpa scroll: **Crosshair**, **Atur**, dan **Pengaturan**.
- **Profil crosshair per game.** Setiap profil menyimpan bentuk, ukuran, opasitas, dan
  posisinya sendiri. Ganti profil dari panel atau tekan **F9**.
- **Warna cepat.** Ganti warna garis dan warna isi tanpa mengedit kode SVG.
- **Kode bagikan.** Setelan bisa disalin sebagai kode `cs1:...` lalu ditempel di komputer
  lain.
- **Pilih layar.** Crosshair bisa diposisikan di monitor mana pun, dengan skala DPI yang
  ikut diperhitungkan.
- Ukuran, opasitas, offset X/Y, tombol geser, dan mode drag overlay (**Atur posisi**).
- 8 template SVG bawaan + editor SVG + muat/simpan file `.svg`. SVG yang tidak valid tidak
  mengganti crosshair yang sedang dipakai.
- Tema gelap dan terang, tersimpan otomatis.
- **Mulai otomatis saat Windows menyala** (mulai diam di tray, crosshair langsung jalan).
- **Cek pembaruan** langsung dari tab Pengaturan, memakai WinHTTP bawaan Windows.
- Tombol X menyembunyikan panel ke system tray; crosshair tetap berjalan. Klik ikon tray
  untuk membuka panel, menampilkan/menyembunyikan crosshair, atau keluar sepenuhnya.
- Installer per pengguna (tanpa admin) lewat wizard atau tombol **Install ke sistem**.
  Pengaturan tetap disimpan saat uninstall, kecuali kamu memilih menghapusnya.
- Ikon aplikasi berbasis SVG dipakai pada jendela, tray, shortcut, dan executable bila
  resource compiler Windows tersedia.

## Cara pakai

1. Jalankan `crosshair-studio.exe`.
2. Di tab **Crosshair**, pilih template atau profil. Muat file SVG atau buka editor kalau
   ingin bentuk sendiri.
3. Di tab **Atur**, sesuaikan ukuran, opasitas, warna, layar, dan posisi. Aktifkan
   **Atur posisi (F8)** untuk menyeret crosshair; Esc atau F8 menguncinya.
4. Tekan **F7** untuk menampilkan atau menyembunyikan crosshair.
5. Menutup panel menyimpannya di tray. Dari tray kamu bisa membuka panel lagi atau keluar.

### Hotkey global

Hotkey tetap dan bisa dipakai walau panel tidak fokus:

| Tombol | Fungsi |
| --- | --- |
| **F7** | Tampilkan / sembunyikan overlay. |
| **F8** | Nyalakan / matikan mode atur posisi. |
| **F9** | Ganti ke profil crosshair berikutnya. |

Hotkey belum bisa diubah dari panel. Kalau bentrok dengan game, ubah di kode
(`src/app.rs`, fungsi `setup_hotkeys`).

### Profil

Profil berguna kalau kamu memakai crosshair berbeda untuk beberapa game. Perubahan yang
kamu lakukan otomatis masuk ke profil yang sedang aktif.

- **Baru** menduplikat profil aktif menjadi profil baru.
- **Hapus** menghapus profil aktif (minimal satu profil harus tersisa).
- Nama profil bisa langsung diedit di kolom sebelah dropdown.
- **F9** berpindah ke profil berikutnya.

### Kode bagikan

Buka **Atur → Bagikan / tempel setelan**. Salin kodenya untuk dibagikan, atau tempel kode
`cs1:...` dari orang lain lalu klik **Terapkan**. Kode berisi SVG, ukuran, opasitas, dan
offset — tanpa data pribadi.

### Layar dan DPI

Di tab **Atur**, pilih layar tujuan. Penempatan memakai koordinat fisik monitor, jadi
crosshair tetap di tengah saat Windows memakai skala 125% atau 150%. Tombol **Tengah**
mengembalikan posisi ke tengah layar yang dipilih, dan **Muat ulang** memeriksa daftar layar
lagi (misalnya setelah mencolok monitor baru).

### Mulai otomatis dan pembaruan

- **Mulai otomatis** menulis satu entri di `HKCU\...\CurrentVersion\Run` dan menjalankan
  aplikasi dengan mode background (panel tersembunyi, crosshair jalan). Kalau memakai versi
  portable, jangan pindahkan file `.exe`-nya setelah mengaktifkan opsi ini.
- **Cek pembaruan** membandingkan versi aplikasi dengan rilis terbaru di GitHub. Kalau ada
  versi baru, tombol **Buka halaman rilis** akan membuka browser. Pemeriksaan berjalan di
  latar belakang dan gagal dengan tenang saat offline.

## Screenshot

| Tab Atur | Tab Pengaturan |
| --- | --- |
| ![Tab Atur](docs/screenshots/panel-atur.png) | ![Tab Pengaturan](docs/screenshots/panel-pengaturan.png) |

![Overlay](docs/screenshots/overlay.png)

> Gambar di atas masih placeholder. Ganti file di `docs/screenshots/` dengan screenshot asli
> tanpa mengubah nama file.

## Build dari source

Prasyarat: Rust (rustup), MSVC Build Tools, dan Windows SDK import libraries.

Cara termudah:

```powershell
.\build.ps1 dev     # build debug
.\build.ps1         # build rilis
```

Skrip itu menyiapkan compiler MSVC dan library Windows SDK otomatis, jadi tidak perlu
membuka "Developer PowerShell for VS". Hasil rilis:
`target\release\crosshair-studio.exe`.

Kalau memakai `cargo` langsung, pastikan environment build MSVC + SDK sudah aktif, lalu:

```powershell
cargo test
cargo run
cargo build --release
```

## Template bawaan

File SVG ada di `assets/templates/` dan disertakan ke dalam binary saat build
(`include_str!`). Menambah template = tambahkan file SVG baru, daftarkan di
`src/templates.rs`.

## Pengaturan tersimpan di

```
%APPDATA%\CrosshairStudio\config.json
```

File ini berisi SVG aktif, profil, ukuran, opasitas, offset, tema, dan layar pilihan. Hapus
file tersebut kalau ingin mulai dari awal.

## Catatan dan batasan

- Overlay berfungsi di atas game dengan mode **borderless/windowed**. Game dengan
  *exclusive fullscreen* tidak bisa ditimpa jendela biasa — ini batasan Windows, bukan bug.
- Teks di dalam SVG (`<text>`) belum didukung karena font resolver tidak dimuat. Gunakan
  bentuk/path.
- Beberapa game dengan anti-cheat ketat dapat menandai aplikasi overlay apa pun. Gunakan
  dengan risiko sendiri.
- Crosshair tetap tampil di atas panel saat panel dibuka. Tutup panel ke tray kalau ingin
  melihat overlay tanpa panel.

## Lisensi

Dirilis dengan lisensi [MIT](LICENSE).
