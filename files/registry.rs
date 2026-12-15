//! Windows registry read helpers for Reason Studios Monotone.

pub const APP_KEY: &str = "Software\\Reason\\Reason Studios Monotone";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Reason Studios Monotone";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Reason Studios Monotone") },
        RegValue { name: "Version",     value: String::from("v4.4.14") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Reason Studios Monotone") },
        RegValue { name: "Publisher",       value: String::from("Reason") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Reason Studios Monotone\\uninstall.exe\"") },
    ]
}
