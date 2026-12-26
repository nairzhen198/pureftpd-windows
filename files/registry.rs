//! Windows registry read helpers for Pureftpd Windows.

pub const APP_KEY: &str = "Software\\Pureftpd\\Pureftpd Windows";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pureftpd Windows";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pureftpd Windows") },
        RegValue { name: "Version",     value: String::from("v1.0.0") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pureftpd Windows") },
        RegValue { name: "Publisher",       value: String::from("Pureftpd") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pureftpd Windows\\uninstall.exe\"") },
    ]
}
