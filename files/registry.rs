//! Windows registry read helpers for Pixologic Zbrushcore 2025.

pub const APP_KEY: &str = "Software\\Pixologic\\Pixologic Zbrushcore 2025";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pixologic Zbrushcore 2025";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pixologic Zbrushcore 2025") },
        RegValue { name: "Version",     value: String::from("v3.8.29") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pixologic Zbrushcore 2025") },
        RegValue { name: "Publisher",       value: String::from("Pixologic") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pixologic Zbrushcore 2025\\uninstall.exe\"") },
    ]
}
