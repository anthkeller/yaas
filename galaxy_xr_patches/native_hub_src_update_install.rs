// Guard desktop self-update staging and launch in native/hub/src/update/install.rs
// On Android XR, app updates are installed via Android PackageInstaller rather than shell scripts.

#[cfg(target_os = "android")]
pub(super) fn stage(_workspace: &Path) -> Result<()> {
    anyhow::bail!("Self-update staging is handled via Android APK install on Galaxy XR.")
}

#[cfg(target_os = "android")]
pub(super) fn launch(_root: &Path, _workspace: &Path, _portable: bool) -> Result<()> {
    anyhow::bail!("Install the updated YAAS APK directly through Android PackageInstaller.")
}

// Note: Change the existing #[cfg(not(target_os = "linux"))] on stage() to:
// #[cfg(not(any(target_os = "linux", target_os = "android")))]
// and wrap the existing desktop launch() in #[cfg(not(target_os = "android"))].
