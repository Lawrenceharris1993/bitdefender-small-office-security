//! Static build info for Bitdefender Small Office Security.

pub const BUILD_VERSION: &str  = "v1.1.8";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "508d08e227f2";
pub const BUILD_TIMESTAMP: u64 = 1772055108;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Bitdefender Small Office Security", BUILD_VERSION, BUILD_CHANNEL)
}
