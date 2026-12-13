use std::path::{Path, PathBuf};
use std::process::Command;

use windows::core::{Interface, HSTRING};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use winreg::enums::{HKEY_CURRENT_USER, KEY_WRITE};
use winreg::RegKey;

const UNINSTALL_KEY: &str =
    "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\CrosshairStudio";
const APP_NAME: &str = "Crosshair Studio";

pub struct Status {
    pub executable: PathBuf,
    pub is_installed: bool,
    pub running_from_install: bool,
}

pub fn status() -> Result<Status, String> {
    let executable = installed_executable()?;
    let registry_entry_exists = registry_key_exists()?;
    let is_installed = registry_entry_exists && executable.is_file();
    let running = std::env::current_exe().map_err(|error| error.to_string())?;
    let running_from_install = same_path(&running, &executable);
    Ok(Status {
        executable,
        is_installed,
        running_from_install,
    })
}

pub struct Options {
    pub directory: PathBuf,
    pub desktop_shortcut: bool,
    pub start_menu_shortcut: bool,
}

pub fn default_directory() -> Result<PathBuf, String> {
    let local_app_data = std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA tidak tersedia.")?;
    Ok(PathBuf::from(local_app_data)
        .join("Programs")
        .join(APP_NAME))
}

pub fn install() -> Result<(), String> {
    install_to(&Options {
        directory: default_directory()?,
        desktop_shortcut: false,
        start_menu_shortcut: true,
    })
    .map(|_| ())
}

pub fn install_to(options: &Options) -> Result<PathBuf, String> {
    if options.directory.as_os_str().is_empty() {
        return Err("Folder instalasi belum dipilih.".to_owned());
    }
    let source = std::env::current_exe().map_err(|error| error.to_string())?;
    let destination = options.directory.join("Crosshair Studio.exe");
    std::fs::create_dir_all(&options.directory).map_err(|error| {
        format!(
            "Gagal membuat folder {}: {error}",
            options.directory.display()
        )
    })?;

    std::fs::copy(&source, &destination).map_err(|error| {
        format!(
            "Gagal menyalin aplikasi ke {}: {error}",
            destination.display()
        )
    })?;

    let mut shortcuts: Vec<PathBuf> = Vec::new();
    let mut add_shortcut = |path: PathBuf| -> Result<(), String> {
        create_shortcut(&destination, &path)?;
        shortcuts.push(path);
        Ok(())
    };

    if options.start_menu_shortcut {
        let path = start_menu_shortcut()?;
        if let Err(error) = add_shortcut(path) {
            let _ = std::fs::remove_file(&destination);
            return Err(format!("Gagal membuat shortcut Start Menu: {error}"));
        }
    }
    if options.desktop_shortcut {
        let path = desktop_shortcut()?;
        if let Err(error) = add_shortcut(path) {
            for shortcut in &shortcuts {
                let _ = std::fs::remove_file(shortcut);
            }
            let _ = std::fs::remove_file(&destination);
            return Err(format!("Gagal membuat shortcut Desktop: {error}"));
        }
    }

    if let Err(error) = write_registry(&destination, &options.directory) {
        for shortcut in &shortcuts {
            let _ = std::fs::remove_file(shortcut);
        }
        let _ = std::fs::remove_file(&destination);
        return Err(format!("Gagal mendaftarkan aplikasi di Windows: {error}"));
    }

    Ok(destination)
}

pub fn uninstall(remove_user_settings: bool) -> Result<(), String> {
    let executable = installed_executable()?;
    let install_dir = executable
        .parent()
        .ok_or_else(|| "Folder instalasi tidak valid.".to_owned())?;
    let start_menu = start_menu_shortcut()?;
    let desktop = desktop_shortcut().ok();
    let config_file = if remove_user_settings {
        Some(
            crate::config::Config::path()
                .ok_or_else(|| "Lokasi pengaturan pengguna tidak ditemukan.".to_owned())?,
        )
    } else {
        None
    };

    let had_start_menu = start_menu.exists();
    let had_desktop = desktop.as_ref().is_some_and(|path| path.exists());
    for shortcut in std::iter::once(&start_menu).chain(desktop.iter()) {
        if shortcut.exists() {
            std::fs::remove_file(shortcut)
                .map_err(|error| format!("Gagal menghapus shortcut: {error}"))?;
        }
    }

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    match hkcu.delete_subkey_all(UNINSTALL_KEY) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("Gagal menghapus entri uninstall: {error}")),
    }

    if let Err(error) = schedule_removal(
        &executable,
        install_dir,
        config_file.as_deref(),
        std::process::id(),
    ) {
        let mut restored = Vec::new();
        if had_start_menu {
            restored.push(create_shortcut(&executable, &start_menu));
        }
        if had_desktop {
            if let Some(desktop) = &desktop {
                restored.push(create_shortcut(&executable, desktop));
            }
        }
        let registry_restore = write_registry(&executable, install_dir);
        let shortcut_restore = restored
            .into_iter()
            .find_map(|result| result.err())
            .unwrap_or_else(|| "ok".to_owned());
        return Err(format!(
            "{error}. Rollback shortcut: {shortcut_restore}; rollback registry: {}",
            registry_restore.map_or_else(|error| error.to_string(), |_| "ok".to_owned())
        ));
    }
    Ok(())
}

fn install_executable() -> Result<PathBuf, String> {
    Ok(default_directory()?.join("Crosshair Studio.exe"))
}

fn installed_executable() -> Result<PathBuf, String> {
    match registry_install_dir()? {
        Some(directory) => Ok(directory.join("Crosshair Studio.exe")),
        None => install_executable(),
    }
}

fn registry_install_dir() -> Result<Option<PathBuf>, String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = match hkcu.open_subkey(UNINSTALL_KEY) {
        Ok(key) => key,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("Gagal membaca lokasi instalasi: {error}")),
    };
    match key.get_value::<String, _>("InstallLocation") {
        Ok(value) if !value.trim().is_empty() => Ok(Some(PathBuf::from(value))),
        _ => Ok(None),
    }
}

fn desktop_shortcut() -> Result<PathBuf, String> {
    let folder = directories::UserDirs::new()
        .and_then(|dirs| dirs.desktop_dir().map(|path| path.to_path_buf()))
        .or_else(|| std::env::var_os("USERPROFILE").map(|home| PathBuf::from(home).join("Desktop")))
        .ok_or("Folder Desktop tidak ditemukan.")?;
    Ok(folder.join("Crosshair Studio.lnk"))
}

fn start_menu_shortcut() -> Result<PathBuf, String> {
    let app_data = std::env::var_os("APPDATA").ok_or("APPDATA tidak tersedia.")?;
    Ok(PathBuf::from(app_data)
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs")
        .join("Crosshair Studio.lnk"))
}

fn registry_key_exists() -> Result<bool, String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    match hkcu.open_subkey(UNINSTALL_KEY) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("Gagal memeriksa status instalasi: {error}")),
    }
}

fn write_registry(executable: &Path, install_dir: &Path) -> std::io::Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu.create_subkey_with_flags(UNINSTALL_KEY, KEY_WRITE)?;
    let display_icon = executable.to_string_lossy().to_string();
    let uninstall_string = format!("\"{}\" --uninstall", executable.display());
    key.set_value("DisplayName", &APP_NAME)?;
    key.set_value("DisplayVersion", &env!("CARGO_PKG_VERSION"))?;
    key.set_value("Publisher", &"Crosshair Studio")?;
    key.set_value("DisplayIcon", &display_icon)?;
    key.set_value(
        "InstallLocation",
        &install_dir.to_string_lossy().to_string(),
    )?;
    key.set_value("UninstallString", &uninstall_string)?;
    key.set_value("NoModify", &1u32)?;
    key.set_value("NoRepair", &1u32)?;
    Ok(())
}

fn create_shortcut(executable: &Path, shortcut: &Path) -> Result<(), String> {
    let folder = shortcut
        .parent()
        .ok_or_else(|| "Folder Start Menu tidak valid.".to_owned())?;
    std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    let executable = executable.to_path_buf();
    let shortcut = shortcut.to_path_buf();
    std::thread::Builder::new()
        .name("create-start-menu-shortcut".to_owned())
        .spawn(move || create_shortcut_on_com_thread(&executable, &shortcut))
        .map_err(|error| error.to_string())?
        .join()
        .map_err(|_| "Thread pembuatan shortcut berhenti.".to_owned())?
}

fn create_shortcut_on_com_thread(executable: &Path, shortcut: &Path) -> Result<(), String> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .ok()
            .map_err(|error| error.to_string())?;
    }
    let _com = ComApartment;

    let link: IShellLinkW = unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }
        .map_err(|error| error.to_string())?;
    use std::os::windows::ffi::OsStrExt;
    let executable_wide: Vec<u16> = executable.as_os_str().encode_wide().collect();
    let executable = HSTRING::from_wide(&executable_wide);
    let working_dir = executable_wide
        .iter()
        .rposition(|unit| *unit == b'\\' as u16)
        .map(|end| HSTRING::from_wide(&executable_wide[..end]))
        .ok_or_else(|| "Folder aplikasi tidak valid.".to_owned())?;

    unsafe {
        link.SetPath(&executable)
            .map_err(|error| error.to_string())?;
        link.SetWorkingDirectory(&working_dir)
            .map_err(|error| error.to_string())?;
        link.SetDescription(&HSTRING::from(APP_NAME))
            .map_err(|error| error.to_string())?;
        let persist: IPersistFile = link.cast().map_err(|error| error.to_string())?;
        persist
            .Save(&HSTRING::from(shortcut.to_string_lossy().as_ref()), true)
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

struct ComApartment;

impl Drop for ComApartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

fn schedule_removal(
    executable: &Path,
    install_dir: &Path,
    config_file: Option<&Path>,
    process_id: u32,
) -> Result<(), String> {
    let quote = |path: &Path| path.to_string_lossy().replace('\'', "''");
    let config_removal = config_file
        .map(|path| {
            format!(
                "Remove-Item -LiteralPath '{}' -Force -ErrorAction SilentlyContinue; ",
                quote(path)
            )
        })
        .unwrap_or_default();
    let script = format!(
        "$pidToWait = {process_id}; while (Get-Process -Id $pidToWait -ErrorAction SilentlyContinue) {{ Start-Sleep -Milliseconds 250 }}; \
         {config_removal}Remove-Item -LiteralPath '{}' -Force -ErrorAction Stop; \
         Remove-Item -LiteralPath '{}' -Force -Recurse -ErrorAction SilentlyContinue",
        quote(executable), quote(install_dir)
    );
    Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ])
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Gagal menjadwalkan penghapusan aplikasi: {error}"))
}

fn same_path(left: &Path, right: &Path) -> bool {
    match (left.canonicalize(), right.canonicalize()) {
        (Ok(left), Ok(right)) => left == right,
        _ => left
            .to_string_lossy()
            .eq_ignore_ascii_case(&right.to_string_lossy()),
    }
}
