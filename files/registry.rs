//! Windows registry read helpers for Redgate Flyway Enterprise 10.

pub const APP_KEY: &str = "Software\\Redgate\\Redgate Flyway Enterprise 10";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Redgate Flyway Enterprise 10";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Redgate Flyway Enterprise 10") },
        RegValue { name: "Version",     value: String::from("v4.3.19") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Redgate Flyway Enterprise 10") },
        RegValue { name: "Publisher",       value: String::from("Redgate") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Redgate Flyway Enterprise 10\\uninstall.exe\"") },
    ]
}
