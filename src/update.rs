//! Cek rilis terbaru di GitHub memakai WinHTTP bawaan Windows.

use std::ffi::c_void;
use std::sync::mpsc::{self, Receiver};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::HINSTANCE;
use windows::Win32::Networking::WinHttp::{
    WinHttpAddRequestHeaders, WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
    WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetTimeouts,
    WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_ADDREQ_FLAG_ADD, WINHTTP_ADDREQ_FLAG_REPLACE,
    WINHTTP_FLAG_SECURE,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

pub const RELEASES_URL: &str =
    "https://github.com/Putzx-lang/crosshair-studio/releases/latest";

const MAX_BODY: usize = 512 * 1024;

#[derive(Clone, Debug)]
pub struct Release {
    pub tag: String,
}

pub fn check() -> Result<Release, String> {
    let json = https_get()?;
    let tag = extract_tag(&json)
        .ok_or_else(|| "Balasan GitHub tidak berisi versi rilis.".to_owned())?;
    Ok(Release { tag })
}

pub fn check_async() -> Receiver<Result<Release, String>> {
    let (sender, receiver) = mpsc::channel();
    std::thread::Builder::new()
        .name("update-check".to_owned())
        .spawn(move || {
            let _ = sender.send(check());
        })
        .ok();
    receiver
}

pub fn is_newer(current: &str, tag: &str) -> bool {
    parse_version(tag) > parse_version(current)
}

pub fn open_releases_page() -> Result<(), String> {
    let url: Vec<u16> = RELEASES_URL.encode_utf16().chain(Some(0)).collect();
    let result: HINSTANCE = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(url.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        Err("Browser tidak bisa dibuka.".to_owned())
    } else {
        Ok(())
    }
}

fn parse_version(text: &str) -> [u32; 3] {
    let trimmed = text.trim().trim_start_matches(['v', 'V']);
    let mut parts = trimmed
        .split(['.', '-', '+'])
        .map(|part| part.parse::<u32>().unwrap_or(0));
    [
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    ]
}

fn extract_tag(json: &str) -> Option<String> {
    let key = json.find("\"tag_name\"")?;
    let rest = &json[key + "\"tag_name\"".len()..];
    let rest = &rest[rest.find(':')? + 1..];
    let rest = &rest[rest.find('"')? + 1..];
    let end = rest.find('"')?;
    Some(rest[..end].to_owned())
}

fn https_get() -> Result<String, String> {
    unsafe {
        let session = WinHttpOpen(
            w!("Crosshair-Studio"),
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return Err("WinHTTP tidak bisa dibuka.".to_owned());
        }
        let session = Handle(session);
        let _ = WinHttpSetTimeouts(session.0, 4000, 4000, 4000, 8000);

        let connect = WinHttpConnect(session.0, w!("api.github.com"), 443, 0);
        if connect.is_null() {
            return Err("Tidak bisa menghubungi GitHub.".to_owned());
        }
        let connect = Handle(connect);

        let request = WinHttpOpenRequest(
            connect.0,
            w!("GET"),
            w!("/repos/Putzx-lang/crosshair-studio/releases/latest"),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if request.is_null() {
            return Err("Permintaan ke GitHub gagal dibuat.".to_owned());
        }
        let request = Handle(request);

        let headers: Vec<u16> = "User-Agent: Crosshair-Studio\r\nAccept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28\r\n"
            .encode_utf16()
            .collect();
        WinHttpAddRequestHeaders(
            request.0,
            &headers,
            WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE,
        )
        .map_err(|error| format!("Header permintaan gagal: {error}"))?;

        WinHttpSendRequest(request.0, None, None, 0, 0, 0)
            .map_err(|error| format!("Permintaan ke GitHub gagal dikirim: {error}"))?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut())
            .map_err(|error| format!("Balasan GitHub gagal diterima: {error}"))?;

        let mut body = Vec::new();
        loop {
            let mut buffer = [0u8; 8192];
            let mut read = 0u32;
            WinHttpReadData(
                request.0,
                buffer.as_mut_ptr() as *mut c_void,
                buffer.len() as u32,
                &mut read,
            )
            .map_err(|error| format!("Balasan GitHub gagal dibaca: {error}"))?;
            if read == 0 {
                break;
            }
            body.extend_from_slice(&buffer[..read as usize]);
            if body.len() >= MAX_BODY {
                break;
            }
        }

        String::from_utf8(body).map_err(|_| "Balasan GitHub bukan teks UTF-8.".to_owned())
    }
}

struct Handle(*mut c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_compare_handles_v_prefix() {
        assert!(!is_newer("0.3.0", "v0.3.0"));
        assert!(is_newer("0.2.9", "v0.3.0"));
        assert!(!is_newer("0.3.0", "v0.2.9"));
    }

    #[test]
    fn version_compare_handles_short_versions() {
        assert!(is_newer("0.2", "v0.2.1"));
        assert!(!is_newer("0.3", "v0.3.0"));
    }

    #[test]
    fn extracts_tag_name() {
        let json = r#"{"url":"https://api.github.com/x","tag_name":"v0.3.0","name":"Rilis"}"#;
        assert_eq!(extract_tag(json).as_deref(), Some("v0.3.0"));
        assert_eq!(extract_tag("{}"), None);
    }
}
