//! Windows registry read helpers for Carbonite Safe Plus.

pub const APP_KEY: &str = "Software\\Carbonite\\Carbonite Safe Plus";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Carbonite Safe Plus";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Carbonite Safe Plus") },
        RegValue { name: "Version",     value: String::from("v1.1.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Carbonite Safe Plus") },
        RegValue { name: "Publisher",       value: String::from("Carbonite") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Carbonite Safe Plus\\uninstall.exe\"") },
    ]
}
