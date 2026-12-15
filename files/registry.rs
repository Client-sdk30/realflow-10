//! Windows registry read helpers for Realflow 10.

pub const APP_KEY: &str = "Software\\Realflow\\Realflow 10";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Realflow 10";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Realflow 10") },
        RegValue { name: "Version",     value: String::from("v3.5.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Realflow 10") },
        RegValue { name: "Publisher",       value: String::from("Realflow") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Realflow 10\\uninstall.exe\"") },
    ]
}
