//! Windows registry read helpers for Magpie Upscaler Pro.

pub const APP_KEY: &str = "Software\\Magpie\\Magpie Upscaler Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Magpie Upscaler Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Magpie Upscaler Pro") },
        RegValue { name: "Version",     value: String::from("v1.2.21") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Magpie Upscaler Pro") },
        RegValue { name: "Publisher",       value: String::from("Magpie") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Magpie Upscaler Pro\\uninstall.exe\"") },
    ]
}
