//! Windows registry read helpers for Movavi Video Editor 2025 Business.

pub const APP_KEY: &str = "Software\\Movavi\\Movavi Video Editor 2025 Business";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Movavi Video Editor 2025 Business";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Movavi Video Editor 2025 Business") },
        RegValue { name: "Version",     value: String::from("v3.5.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Movavi Video Editor 2025 Business") },
        RegValue { name: "Publisher",       value: String::from("Movavi") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Movavi Video Editor 2025 Business\\uninstall.exe\"") },
    ]
}
