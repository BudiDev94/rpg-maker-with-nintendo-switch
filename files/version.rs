//! Static build info for Rpg Maker With Nintendo Switch.

pub const BUILD_VERSION: &str  = "v4.6.8";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "abf69e185944";
pub const BUILD_TIMESTAMP: u64 = 1771836059;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Rpg Maker With Nintendo Switch", BUILD_VERSION, BUILD_CHANNEL)
}
