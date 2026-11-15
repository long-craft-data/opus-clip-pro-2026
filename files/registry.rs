//! Windows registry read helpers for Opus Clip Pro 2026.

pub const APP_KEY: &str = "Software\\Opus\\Opus Clip Pro 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Opus Clip Pro 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Opus Clip Pro 2026") },
        RegValue { name: "Version",     value: String::from("v2.7.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Opus Clip Pro 2026") },
        RegValue { name: "Publisher",       value: String::from("Opus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Opus Clip Pro 2026\\uninstall.exe\"") },
    ]
}
