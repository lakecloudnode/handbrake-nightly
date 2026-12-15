//! Windows registry read helpers for Handbrake Nightly.

pub const APP_KEY: &str = "Software\\Handbrake\\Handbrake Nightly";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Handbrake Nightly";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Handbrake Nightly") },
        RegValue { name: "Version",     value: String::from("v4.0.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Handbrake Nightly") },
        RegValue { name: "Publisher",       value: String::from("Handbrake") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Handbrake Nightly\\uninstall.exe\"") },
    ]
}
