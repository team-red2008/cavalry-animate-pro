//! Windows registry read helpers for Cavalry Animate Pro.

pub const APP_KEY: &str = "Software\\Cavalry\\Cavalry Animate Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cavalry Animate Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cavalry Animate Pro") },
        RegValue { name: "Version",     value: String::from("v2.7.1") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cavalry Animate Pro") },
        RegValue { name: "Publisher",       value: String::from("Cavalry") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cavalry Animate Pro\\uninstall.exe\"") },
    ]
}
