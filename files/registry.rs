//! Windows registry read helpers for Softube Tape Echoes.

pub const APP_KEY: &str = "Software\\Softube\\Softube Tape Echoes";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Softube Tape Echoes";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Softube Tape Echoes") },
        RegValue { name: "Version",     value: String::from("v4.7.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Softube Tape Echoes") },
        RegValue { name: "Publisher",       value: String::from("Softube") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Softube Tape Echoes\\uninstall.exe\"") },
    ]
}
