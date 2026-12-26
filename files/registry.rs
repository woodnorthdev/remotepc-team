//! Windows registry read helpers for Remotepc Team.

pub const APP_KEY: &str = "Software\\Remotepc\\Remotepc Team";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Remotepc Team";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Remotepc Team") },
        RegValue { name: "Version",     value: String::from("v4.6.27") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Remotepc Team") },
        RegValue { name: "Publisher",       value: String::from("Remotepc") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Remotepc Team\\uninstall.exe\"") },
    ]
}
