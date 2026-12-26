//! Windows registry read helpers for Sortmyfiles Pro.

pub const APP_KEY: &str = "Software\\Sortmyfiles\\Sortmyfiles Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sortmyfiles Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sortmyfiles Pro") },
        RegValue { name: "Version",     value: String::from("v2.1.18") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sortmyfiles Pro") },
        RegValue { name: "Publisher",       value: String::from("Sortmyfiles") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sortmyfiles Pro\\uninstall.exe\"") },
    ]
}
