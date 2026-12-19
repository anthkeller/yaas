// Replace resolve_binary_path() in native/hub/src/utils.rs
// On Android XR (API 34+), SELinux permits execve() inside ApplicationInfo.nativeLibraryDir.
// Bundled helpers (libadb.so, librclone.so, lib7zz.so) are shipped in jniLibs/arm64-v8a/lib<name>.so.

#[instrument(level = "debug", ret, skip(custom_path))]
pub(crate) fn resolve_binary_path(custom_path: Option<&str>, base_name: &str) -> Result<PathBuf> {
    #[cfg(target_os = "windows")]
    const CANDIDATES: [&str; 2] = [".exe", ""];
    #[cfg(not(target_os = "windows"))]
    const CANDIDATES: [&str; 1] = [""];

    fn try_in_dir(dir: &Path, base: &str) -> Option<PathBuf> {
        for ext in CANDIDATES {
            let candidate =
                if ext.is_empty() { dir.join(base) } else { dir.join(format!("{base}{ext}")) };
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        None
    }

    // 0) Android XR: resolve packaged lib<base_name>.so inside nativeLibraryDir first
    #[cfg(target_os = "android")]
    {
        if let Ok(native_dir) = env::var("YAAS_NATIVE_LIB_DIR") {
            let dir = Path::new(&native_dir);
            let lib_candidate = dir.join(format!("lib{base_name}.so"));
            if lib_candidate.is_file() {
                return Ok(lib_candidate);
            }
            if let Some(found) = try_in_dir(dir, base_name) {
                return Ok(found);
            }
        }
    }

    // 1) Try the user-provided path, if any
    if let Some(raw) = custom_path.filter(|s| !s.trim().is_empty()) {
        trace!(raw, "Trying to resolve from custom path");
        let as_path = PathBuf::from(raw);
        if as_path.is_file() {
            return Ok(as_path);
        }
        if as_path.is_dir() {
            if let Some(found) = try_in_dir(&as_path, base_name) {
                return Ok(found);
            }
        }
        if let Ok(exe) = env::current_exe() {
            if let Some(dir) = exe.parent() {
                if let Some(found) = try_in_dir(dir, base_name) {
                    return Ok(found);
                }
            }
        }
        if let Ok(found) = which::which(raw) {
            return Ok(found);
        }
        warn!(raw, "Custom path did not resolve, looking for binary by name");
    }

    // 2) Next to current executable (desktop bundled)
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            if let Some(found) = try_in_dir(dir, base_name) {
                return Ok(found);
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Ok(app_dir) = env::var("APPDIR") {
            if !app_dir.is_empty() {
                if let Some(found) = try_in_dir(&Path::new(&app_dir).join("usr/bin"), base_name) {
                    return Ok(found);
                }
            }
        }
        if let Ok(appimage) = env::var("APPIMAGE") {
            if !appimage.is_empty() {
                if let Some(dir) = Path::new(&appimage).parent() {
                    if let Some(found) = try_in_dir(dir, base_name) {
                        return Ok(found);
                    }
                }
            }
        }
    }

    // 3) PATH search
    if let Ok(found) = which::which(base_name) {
        return Ok(found);
    }

    Err(anyhow::anyhow!(
        "{} binary not found (checked Android nativeLibraryDir, custom path, PATH, and app directory)",
        base_name
    ))
}
