//! Static build info for Beyond Compare Pro 5 Sftp.

pub const BUILD_VERSION: &str  = "v3.4.14";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "baae4aab2b3a";
pub const BUILD_TIMESTAMP: u64 = 1725906205;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Beyond Compare Pro 5 Sftp", BUILD_VERSION, BUILD_CHANNEL)
}
