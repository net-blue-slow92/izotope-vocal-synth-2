//! Windows registry read helpers for Izotope Vocal Synth 2.

pub const APP_KEY: &str = "Software\\Izotope\\Izotope Vocal Synth 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Izotope Vocal Synth 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Izotope Vocal Synth 2") },
        RegValue { name: "Version",     value: String::from("v3.8.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Izotope Vocal Synth 2") },
        RegValue { name: "Publisher",       value: String::from("Izotope") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Izotope Vocal Synth 2\\uninstall.exe\"") },
    ]
}
