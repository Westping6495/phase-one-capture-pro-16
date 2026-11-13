//! Windows registry read helpers for Phase One Capture Pro 16.

pub const APP_KEY: &str = "Software\\Phase\\Phase One Capture Pro 16";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Phase One Capture Pro 16";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Phase One Capture Pro 16") },
        RegValue { name: "Version",     value: String::from("v2.4.11") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Phase One Capture Pro 16") },
        RegValue { name: "Publisher",       value: String::from("Phase") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Phase One Capture Pro 16\\uninstall.exe\"") },
    ]
}
