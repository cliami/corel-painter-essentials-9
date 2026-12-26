//! Windows registry read helpers for Corel Painter Essentials 9.

pub const APP_KEY: &str = "Software\\Corel\\Corel Painter Essentials 9";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Corel Painter Essentials 9";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Corel Painter Essentials 9") },
        RegValue { name: "Version",     value: String::from("v4.3.19") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Corel Painter Essentials 9") },
        RegValue { name: "Publisher",       value: String::from("Corel") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Corel Painter Essentials 9\\uninstall.exe\"") },
    ]
}
