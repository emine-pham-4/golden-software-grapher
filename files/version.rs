//! Static build info for Golden Software Grapher.

pub const BUILD_VERSION: &str  = "v3.2.23";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "ba3e17886dc1";
pub const BUILD_TIMESTAMP: u64 = 1704621594;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Golden Software Grapher", BUILD_VERSION, BUILD_CHANNEL)
}
