//! Windows registry read helpers for Proseries Tax 2026.

pub const APP_KEY: &str = "Software\\Proseries\\Proseries Tax 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Proseries Tax 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Proseries Tax 2026") },
        RegValue { name: "Version",     value: String::from("v3.5.9") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Proseries Tax 2026") },
        RegValue { name: "Publisher",       value: String::from("Proseries") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Proseries Tax 2026\\uninstall.exe\"") },
    ]
}
