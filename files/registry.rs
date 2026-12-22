//! Windows registry read helpers for Tabby Coder.

pub const APP_KEY: &str = "Software\\Tabby\\Tabby Coder";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tabby Coder";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tabby Coder") },
        RegValue { name: "Version",     value: String::from("v1.7.21") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tabby Coder") },
        RegValue { name: "Publisher",       value: String::from("Tabby") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tabby Coder\\uninstall.exe\"") },
    ]
}
