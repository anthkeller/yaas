// Append to native/hub/src/sys_proxy.rs right after the #[cfg(target_os = "linux")] mod platform block.
// Fixes compile error: unresolved module `platform` when targeting aarch64-linux-android.

#[cfg(target_os = "android")]
mod platform {
    use std::env;

    use anyhow::Result;

    use super::{ProxyKind, proxy_url};

    pub(super) fn read_proxy() -> Result<Option<String>> {
        let candidates = [
            ("HTTPS_PROXY", ProxyKind::Http),
            ("https_proxy", ProxyKind::Http),
            ("HTTP_PROXY", ProxyKind::Http),
            ("http_proxy", ProxyKind::Http),
            ("ALL_PROXY", ProxyKind::Socks),
            ("all_proxy", ProxyKind::Socks),
        ];

        for (key, kind) in candidates {
            if let Ok(raw) = env::var(key) {
                if let Some(url) = proxy_url(&raw, kind) {
                    return Ok(Some(url));
                }
            }
        }

        Ok(None)
    }
}
