//! Windows registry read helpers for Bitdefender Small Office Security.

pub const APP_KEY: &str = "Software\\Bitdefender\\Bitdefender Small Office Security";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Bitdefender Small Office Security";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Bitdefender Small Office Security") },
        RegValue { name: "Version",     value: String::from("v1.1.8") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Bitdefender Small Office Security") },
        RegValue { name: "Publisher",       value: String::from("Bitdefender") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Bitdefender Small Office Security\\uninstall.exe\"") },
    ]
}
