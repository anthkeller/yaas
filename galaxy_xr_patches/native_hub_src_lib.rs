// Patch for native/hub/src/lib.rs
// 1. Guard MiMalloc so Android uses bionic's native allocator (avoids NDK arm64 link/alignment aborts).
// 2. Update resolve_app_dir() to honor YAAS_DATA_DIR injected by MainActivity.kt instead of panicking on dirs::data_dir().

#[cfg(not(target_os = "android"))]
use mimalloc::MiMalloc;

#[cfg(not(target_os = "android"))]
#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

fn resolve_app_dir(portable_mode: bool) -> PathBuf {
    // Android XR: MainActivity.kt sets YAAS_DATA_DIR to applicationContext.filesDir/yaas_data
    if let Ok(explicit_dir) = std::env::var("YAAS_DATA_DIR") {
        let trimmed = explicit_dir.trim();
        if !trimmed.is_empty() {
            let path = PathBuf::from(trimmed);
            let _ = std::fs::create_dir_all(&path);
            return path;
        }
    }

    if portable_mode && cfg!(any(target_os = "windows", target_os = "linux")) {
        if let Some(portable_dir) = resolve_portable_app_dir() {
            return portable_dir;
        } else {
            panic!("--portable requested but failed to resolve executable path");
        }
    }

    let data_dir = dirs::data_dir().unwrap_or_else(|| {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
    });

    if cfg!(target_os = "macos") {
        data_dir.join("io.github.skrimix.yaas")
    } else {
        data_dir.join("YAAS")
    }
}
