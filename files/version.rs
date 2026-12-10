//! Static build info for Orchestral Tools Sine Player.

pub const BUILD_VERSION: &str  = "v1.8.14";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "dcc62c4fcfc9";
pub const BUILD_TIMESTAMP: u64 = 1785136952;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Orchestral Tools Sine Player", BUILD_VERSION, BUILD_CHANNEL)
}
