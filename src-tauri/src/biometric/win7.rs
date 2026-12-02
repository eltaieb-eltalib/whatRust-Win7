//! Windows 7 build: Windows Hello (WinRT) does not exist, so the optional
//! biometric shortcut is reported as unsupported. The password lock still works.
use super::Availability;

pub fn availability() -> Availability {
    Availability::Unsupported
}

pub fn authenticate(_app: &tauri::AppHandle, _reason: &str) -> Result<bool, String> {
    Err("Windows Hello is not available on Windows 7".into())
}
