//! Windows registry read helpers for Openvpn Connect 3.

pub const APP_KEY: &str = "Software\\Openvpn\\Openvpn Connect 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Openvpn Connect 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Openvpn Connect 3") },
        RegValue { name: "Version",     value: String::from("v2.9.14") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Openvpn Connect 3") },
        RegValue { name: "Publisher",       value: String::from("Openvpn") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Openvpn Connect 3\\uninstall.exe\"") },
    ]
}
