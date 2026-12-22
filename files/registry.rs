//! Windows registry read helpers for Mcp Inspector.

pub const APP_KEY: &str = "Software\\Mcp\\Mcp Inspector";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mcp Inspector";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mcp Inspector") },
        RegValue { name: "Version",     value: String::from("v4.3.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mcp Inspector") },
        RegValue { name: "Publisher",       value: String::from("Mcp") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mcp Inspector\\uninstall.exe\"") },
    ]
}
