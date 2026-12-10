//! Windows registry read helpers for Etc Eos Family.

pub const APP_KEY: &str = "Software\\Etc\\Etc Eos Family";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Etc Eos Family";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Etc Eos Family") },
        RegValue { name: "Version",     value: String::from("v3.0.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Etc Eos Family") },
        RegValue { name: "Publisher",       value: String::from("Etc") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Etc Eos Family\\uninstall.exe\"") },
    ]
}
