//! Windows registry read helpers for Beyond Compare Pro 5 Sftp.

pub const APP_KEY: &str = "Software\\Beyond\\Beyond Compare Pro 5 Sftp";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Beyond Compare Pro 5 Sftp";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Beyond Compare Pro 5 Sftp") },
        RegValue { name: "Version",     value: String::from("v3.4.14") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Beyond Compare Pro 5 Sftp") },
        RegValue { name: "Publisher",       value: String::from("Beyond") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Beyond Compare Pro 5 Sftp\\uninstall.exe\"") },
    ]
}
