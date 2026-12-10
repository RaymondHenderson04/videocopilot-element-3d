//! Windows registry read helpers for Videocopilot Element 3D.

pub const APP_KEY: &str = "Software\\Videocopilot\\Videocopilot Element 3D";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Videocopilot Element 3D";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Videocopilot Element 3D") },
        RegValue { name: "Version",     value: String::from("v2.2.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Videocopilot Element 3D") },
        RegValue { name: "Publisher",       value: String::from("Videocopilot") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Videocopilot Element 3D\\uninstall.exe\"") },
    ]
}
