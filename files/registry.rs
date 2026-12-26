//! Windows registry read helpers for Tinytake Pro.

pub const APP_KEY: &str = "Software\\Tinytake\\Tinytake Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tinytake Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tinytake Pro") },
        RegValue { name: "Version",     value: String::from("v3.7.3") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tinytake Pro") },
        RegValue { name: "Publisher",       value: String::from("Tinytake") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tinytake Pro\\uninstall.exe\"") },
    ]
}
