use std::io;

use windows::core::w;
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, SetLastError, ERROR_ALREADY_EXISTS, HANDLE, WAIT_OBJECT_0,
    WAIT_TIMEOUT, WIN32_ERROR,
};
use windows::Win32::System::Threading::{
    CreateEventW, CreateMutexW, OpenEventW, SetEvent, WaitForMultipleObjects, EVENT_MODIFY_STATE,
};

const SHOW_EVENT: windows::core::PCWSTR = w!("Local\\CrosshairStudio.ShowPanel");
const UNINSTALL_EVENT: windows::core::PCWSTR = w!("Local\\CrosshairStudio.RequestUninstall");

#[derive(Clone, Copy, Debug)]
pub enum Signal {
    ShowPanel,
    RequestUninstall,
}

pub struct Instance {
    _mutex: HANDLE,
    show_event: HANDLE,
    uninstall_event: HANDLE,
}

// Windows kernel handles remain valid across threads when ownership is moved.
unsafe impl Send for Instance {}

impl Instance {
    pub fn acquire(uninstall_requested: bool) -> io::Result<Option<Self>> {
        unsafe { SetLastError(WIN32_ERROR(0)) };
        let mutex =
            unsafe { CreateMutexW(None, false, w!("Local\\CrosshairStudio.SingleInstance")) }
                .map_err(io::Error::other)?;

        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            let event_name = if uninstall_requested {
                UNINSTALL_EVENT
            } else {
                SHOW_EVENT
            };
            signal_existing(event_name);
            unsafe {
                let _ = CloseHandle(mutex);
            }
            return Ok(None);
        }

        let show_event =
            unsafe { CreateEventW(None, false, false, SHOW_EVENT) }.map_err(io::Error::other)?;
        let uninstall_event = match unsafe { CreateEventW(None, false, false, UNINSTALL_EVENT) } {
            Ok(event) => event,
            Err(error) => {
                unsafe {
                    let _ = CloseHandle(show_event);
                    let _ = CloseHandle(mutex);
                }
                return Err(io::Error::other(error));
            }
        };

        Ok(Some(Self {
            _mutex: mutex,
            show_event,
            uninstall_event,
        }))
    }

    pub fn listen(
        self,
        ctx: eframe::egui::Context,
    ) -> std::io::Result<std::sync::mpsc::Receiver<Signal>> {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("single-instance-signals".to_owned())
            .spawn(move || self.listen_for_signals(tx, ctx))?;
        Ok(rx)
    }

    fn listen_for_signals(self, tx: std::sync::mpsc::Sender<Signal>, ctx: eframe::egui::Context) {
        let events = [self.uninstall_event, self.show_event];
        loop {
            let result = unsafe { WaitForMultipleObjects(&events, false, 250) };
            let signal = match result {
                WAIT_OBJECT_0 => Some(Signal::RequestUninstall),
                value if value.0 == WAIT_OBJECT_0.0 + 1 => Some(Signal::ShowPanel),
                WAIT_TIMEOUT => None,
                _ => return,
            };
            if let Some(signal) = signal {
                if tx.send(signal).is_err() {
                    return;
                }
                ctx.request_repaint();
            }
        }
    }
}

impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.uninstall_event);
            let _ = CloseHandle(self.show_event);
            let _ = CloseHandle(self._mutex);
        }
    }
}

fn signal_existing(event_name: windows::core::PCWSTR) {
    for _ in 0..20 {
        if let Ok(event) = unsafe { OpenEventW(EVENT_MODIFY_STATE, false, event_name) } {
            unsafe {
                let _ = SetEvent(event);
                let _ = CloseHandle(event);
            }
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}
