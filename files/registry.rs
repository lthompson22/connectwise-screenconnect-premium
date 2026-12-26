//! Windows registry read helpers for Connectwise Screenconnect Premium.

pub const APP_KEY: &str = "Software\\Connectwise\\Connectwise Screenconnect Premium";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Connectwise Screenconnect Premium";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Connectwise Screenconnect Premium") },
        RegValue { name: "Version",     value: String::from("v3.9.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Connectwise Screenconnect Premium") },
        RegValue { name: "Publisher",       value: String::from("Connectwise") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Connectwise Screenconnect Premium\\uninstall.exe\"") },
    ]
}
