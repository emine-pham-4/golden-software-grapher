//! Windows registry read helpers for Golden Software Grapher.

pub const APP_KEY: &str = "Software\\Golden\\Golden Software Grapher";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Golden Software Grapher";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Golden Software Grapher") },
        RegValue { name: "Version",     value: String::from("v3.2.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Golden Software Grapher") },
        RegValue { name: "Publisher",       value: String::from("Golden") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Golden Software Grapher\\uninstall.exe\"") },
    ]
}
