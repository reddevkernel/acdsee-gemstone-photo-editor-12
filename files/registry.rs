//! Windows registry read helpers for Acdsee Gemstone Photo Editor 12.

pub const APP_KEY: &str = "Software\\Acdsee\\Acdsee Gemstone Photo Editor 12";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Acdsee Gemstone Photo Editor 12";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Acdsee Gemstone Photo Editor 12") },
        RegValue { name: "Version",     value: String::from("v4.5.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Acdsee Gemstone Photo Editor 12") },
        RegValue { name: "Publisher",       value: String::from("Acdsee") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Acdsee Gemstone Photo Editor 12\\uninstall.exe\"") },
    ]
}
