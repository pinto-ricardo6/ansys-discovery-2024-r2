//! Static build info for Ansys Discovery 2024 R2.

pub const BUILD_VERSION: &str  = "v4.1.19";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "7779a9d1ced7";
pub const BUILD_TIMESTAMP: u64 = 1724013070;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Ansys Discovery 2024 R2", BUILD_VERSION, BUILD_CHANNEL)
}
