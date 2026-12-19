//! Process environment access. Returns `None`/`false` on browser `wasm32`
//! (`wasm32-unknown-unknown`), where there is no process environment, and keeps `std::env`
//! lookups in one place (including WASI).

/// Reads the UTF-8 environment variable `name`, or `None` if unset, non-UTF-8, or in a browser.
pub fn var(name: &str) -> Option<String> {
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    {
        let _ = name;
        None
    }
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    {
        #[allow(clippy::disallowed_methods)]
        std::env::var(name).ok()
    }
}

/// Reads the OS-string environment variable `name`, or `None` if unset or in a browser.
pub fn var_os(name: &str) -> Option<std::ffi::OsString> {
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    {
        let _ = name;
        None
    }
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    {
        std::env::var_os(name)
    }
}

/// Returns `true` when `name` is set to `"1"`, `"true"`, `"TRUE"`, or `"yes"`.
pub fn flag(name: &str) -> bool {
    matches!(var(name).as_deref(), Some("1" | "true" | "TRUE" | "yes"))
}

/// Returns `true` when `/etc/os-release` content declares Aurora OS (`ID=auroraos`), ignoring
/// surrounding whitespace, matching quotes around the value, and comment lines without `=`.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub fn aurora_os_release(content: &str) -> bool {
    content.lines().any(|line| {
        let Some((key, value)) = line.split_once('=') else { return false; };
        key.trim() == "ID"
            && value.trim().trim_matches(|c| c == '"' || c == '\'').eq("auroraos")
    })
}

/// Returns `true` on Linux when `/etc/os-release` declares Aurora OS (`ID=auroraos`).
///
/// Cached once per process; always `false` off Linux (including `wasm32`).
pub fn running_on_aurora() -> bool {
    #[cfg(target_os = "linux")]
    {
        static AURORA: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *AURORA.get_or_init(|| {
            std::fs::read_to_string("/etc/os-release")
                .is_ok_and(|content| aurora_os_release(&content))
        })
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}
