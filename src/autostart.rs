//! Jalankan otomatis saat Windows menyala lewat HKCU Run (tanpa admin).

use std::path::Path;

use winreg::enums::{HKEY_CURRENT_USER, KEY_SET_VALUE};
use winreg::RegKey;

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const VALUE_NAME: &str = "CrosshairStudio";

pub fn command_line(executable: &Path) -> String {
    format!("\"{}\" --background", executable.display())
}

pub fn is_enabled() -> Result<bool, String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = match hkcu.open_subkey(RUN_KEY) {
        Ok(key) => key,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(format!("Gagal membaca pengaturan autostart: {error}")),
    };
    match key.get_value::<String, _>(VALUE_NAME) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("Gagal membaca pengaturan autostart: {error}")),
    }
}

pub fn set_enabled(enable: bool) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if enable {
        let executable = std::env::current_exe()
            .map_err(|error| format!("Lokasi aplikasi tidak ditemukan: {error}"))?;
        let (key, _) = hkcu
            .create_subkey(RUN_KEY)
            .map_err(|error| format!("Gagal membuka entri autostart: {error}"))?;
        key.set_value(VALUE_NAME, &command_line(&executable))
            .map_err(|error| format!("Gagal menyimpan autostart: {error}"))
    } else {
        let key = match hkcu.open_subkey_with_flags(RUN_KEY, KEY_SET_VALUE) {
            Ok(key) => key,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(format!("Gagal membuka entri autostart: {error}")),
        };
        match key.delete_value(VALUE_NAME) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(format!("Gagal menghapus autostart: {error}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_line_quotes_path_and_adds_background() {
        let path = Path::new("C:\\Program Files\\Crosshair Studio\\Crosshair Studio.exe");
        assert_eq!(command_line(path), "\"C:\\Program Files\\Crosshair Studio\\Crosshair Studio.exe\" --background");
    }
}
