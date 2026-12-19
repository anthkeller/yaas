// Replace resolve_7z_path() in native/hub/src/archive.rs
// Fixes compile error: CANDIDATES is undefined when target_os = "android".

#[instrument(level = "debug", err)]
fn resolve_7z_path() -> Result<PathBuf> {
    #[cfg(target_os = "windows")]
    const CANDIDATES: &[&str] = &["7za", "7z", "7zz"];
    #[cfg(target_os = "linux")]
    const CANDIDATES: &[&str] = &["7zzs", "7zz", "7za", "7z"];
    #[cfg(target_os = "macos")]
    const CANDIDATES: &[&str] = &["7zz", "7za", "7z"];
    #[cfg(target_os = "android")]
    const CANDIDATES: &[&str] = &["7zz", "7za", "7z"];

    for name in CANDIDATES {
        if let Ok(path) = resolve_binary_path(None, name) {
            debug!(path = %path.display(), "Resolved 7-Zip binary path");
            return Ok(path);
        }
    }

    Err(anyhow!("7-Zip binary not found (tried {:?})", CANDIDATES))
}
