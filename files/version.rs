//! Static build info for Siemens Solid Edge 2024.

pub const BUILD_VERSION: &str  = "v3.1.2";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "c279f260bd0b";
pub const BUILD_TIMESTAMP: u64 = 1773166436;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Siemens Solid Edge 2024", BUILD_VERSION, BUILD_CHANNEL)
}
