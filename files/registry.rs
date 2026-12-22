//! Windows registry read helpers for Waves Eddie Kramer Pie.

pub const APP_KEY: &str = "Software\\Waves\\Waves Eddie Kramer Pie";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Waves Eddie Kramer Pie";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Waves Eddie Kramer Pie") },
        RegValue { name: "Version",     value: String::from("v3.2.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Waves Eddie Kramer Pie") },
        RegValue { name: "Publisher",       value: String::from("Waves") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Waves Eddie Kramer Pie\\uninstall.exe\"") },
    ]
}
