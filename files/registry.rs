//! Windows registry read helpers for Project Sam Symphobia 4 Pandora.

pub const APP_KEY: &str = "Software\\Project\\Project Sam Symphobia 4 Pandora";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Project Sam Symphobia 4 Pandora";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Project Sam Symphobia 4 Pandora") },
        RegValue { name: "Version",     value: String::from("v1.0.29") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Project Sam Symphobia 4 Pandora") },
        RegValue { name: "Publisher",       value: String::from("Project") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Project Sam Symphobia 4 Pandora\\uninstall.exe\"") },
    ]
}
