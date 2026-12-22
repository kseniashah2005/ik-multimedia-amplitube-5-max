//! Windows registry read helpers for Ik Multimedia Amplitube 5 Max.

pub const APP_KEY: &str = "Software\\Ik\\Ik Multimedia Amplitube 5 Max";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ik Multimedia Amplitube 5 Max";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ik Multimedia Amplitube 5 Max") },
        RegValue { name: "Version",     value: String::from("v2.3.29") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ik Multimedia Amplitube 5 Max") },
        RegValue { name: "Publisher",       value: String::from("Ik") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ik Multimedia Amplitube 5 Max\\uninstall.exe\"") },
    ]
}
