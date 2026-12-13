# Crosshair Studio v0.3.1

Rilis perbaikan kecil. Fokusnya hotkey yang lebih aman saat bermain game, plus README
dengan screenshot asli.

## Yang berubah

- **Hotkey global sekarang Shift+F7 / Shift+F8 / Shift+F9.** Kombinasi Shift dipakai
  supaya tidak bentrok dengan tombol F7/F8/F9 yang sering dipakai game.
- **Registrasi hotkey lebih tahan gagal.** Kalau salah satu kombinasi sudah dipakai
  aplikasi lain, dua kombinasi lainnya tetap berjalan. Peringatan muncul di tab
  **Pengaturan**.
- **README diperbarui.** Screenshot asli dari aplikasi dan contoh overlay di game, logo
  proyek, catatan bahwa aplikasi dibangun dengan bantuan AI, dan imbauan supaya memaklumi
  kalau masih ada bug.
- **Tips hotkey di game.** Kalau hotkey tidak merespons saat game sedang fokus, jalankan
  game dan Crosshair Studio dengan tingkat hak yang sama (sama-sama tanpa administrator,
  atau sama-sama sebagai administrator).

## Catatan

- Ukuran file tetap sekitar 7,8 MB.
- Format `config.json` tidak berubah, jadi pengaturan dan profil dari v0.3.0 langsung
  terbaca.
- Hotkey masih belum bisa diubah dari panel. Kalau perlu kombinasi lain, ubah di
  `src/app.rs`, fungsi `setup_hotkeys`.

## Cara pakai

1. Unduh `crosshair-studio.exe` (portable) atau `crosshair-studio-setup.exe` (installer).
2. Tekan **Shift+F7** untuk menampilkan/menyembunyikan crosshair.
3. **Shift+F8** untuk mode atur posisi, **Shift+F9** untuk ganti profil.
4. Menutup panel menyimpannya di tray; buka lagi lewat ikon tray.
