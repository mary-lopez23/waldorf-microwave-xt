//! Static build info for Waldorf Microwave Xt.

pub const BUILD_VERSION: &str  = "v1.3.0";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "f40df0df38db";
pub const BUILD_TIMESTAMP: u64 = 1726311309;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Waldorf Microwave Xt", BUILD_VERSION, BUILD_CHANNEL)
}
