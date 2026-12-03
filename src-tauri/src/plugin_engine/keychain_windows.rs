//! Windows `ctx.host.keychain.readGenericPassword`: read-only, whitelisted
//! Credential Manager targets via `CredReadW`. Writes and deletes stay unsupported.
//!
//! go-keyring names Windows generic credentials `"<service>:<username>"` and stores the
//! secret as raw UTF-8 bytes (zalando/go-keyring `keyring_windows.go`, `credName`).

use rquickjs::{Ctx, Exception};
use windows::Win32::Foundation::ERROR_NOT_FOUND;
use windows::Win32::Security::Credentials::{CRED_TYPE_GENERIC, CREDENTIALW, CredFree, CredReadW};
use windows::core::HSTRING;

/// (service, account, Credential Manager target). Only these targets are ever read.
const READ_WHITELIST: &[(&str, Option<&str>, &str)] = &[
    // agy: go-keyring Set("gemini", "antigravity", ...).
    ("gemini", Some("antigravity"), "gemini:antigravity"),
    // gh CLI: active account token lives in the unkeyed slot ("gh:" + host, user "").
    // cli/cli internal/config/config.go: keyringServiceName, TokenFromKeyring, setActiveCredential.
    ("gh:github.com", None, "gh:github.com:"),
    #[cfg(test)]
    ("OpenUsage Test", Some("t0073"), "OpenUsage Test:t0073"),
    #[cfg(test)]
    (
        "OpenUsage Test",
        Some("t0073-js"),
        "OpenUsage Test:t0073-js",
    ),
];

pub(crate) enum KeychainRead {
    /// Not whitelisted: caller keeps the existing "unsupported" error.
    Unsupported,
    NotFound,
    Found(String),
    Failed(String),
}

fn whitelisted_target(service: &str, account: Option<&str>) -> Option<&'static str> {
    READ_WHITELIST
        .iter()
        .find(|(s, a, _)| *s == service && *a == account)
        .map(|(_, _, target)| *target)
}

pub(crate) fn read_generic_password(service: &str, account: Option<&str>) -> KeychainRead {
    match whitelisted_target(service, account) {
        Some(target) => read_target(target),
        None => KeychainRead::Unsupported,
    }
}

fn read_target(target: &str) -> KeychainRead {
    let mut cred: *mut CREDENTIALW = std::ptr::null_mut();
    let target_w = HSTRING::from(target);
    if let Err(e) = unsafe { CredReadW(&target_w, CRED_TYPE_GENERIC, None, &mut cred) } {
        if e.code() == ERROR_NOT_FOUND.to_hresult() {
            return KeychainRead::NotFound;
        }
        return KeychainRead::Failed(format!("CredReadW failed: {}", e.code()));
    }
    let bytes = unsafe {
        let c = &*cred;
        let bytes = if c.CredentialBlob.is_null() || c.CredentialBlobSize == 0 {
            Vec::new()
        } else {
            std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize).to_vec()
        };
        CredFree(cred as *const core::ffi::c_void);
        bytes
    };
    match String::from_utf8(bytes) {
        Ok(text) => KeychainRead::Found(text.trim().to_string()),
        Err(_) => KeychainRead::Failed("credential blob is not UTF-8".to_string()),
    }
}

/// Log suffix for an optional account; account is always redacted.
fn account_log_suffix(account: Option<&str>) -> String {
    account
        .map(|value| format!(", account={}", super::redact_value(value)))
        .unwrap_or_default()
}

/// JS-facing read. Same error shapes as the macOS branch; the secret is never logged.
pub(super) fn read_for_plugin(
    ctx: &Ctx<'_>,
    plugin_id: &str,
    service: &str,
    account: Option<&str>,
) -> rquickjs::Result<String> {
    let suffix = account_log_suffix(account);
    match read_generic_password(service, account) {
        KeychainRead::Unsupported => {
            let message = super::unsupported_host_api_message("ctx.host.keychain", "macOS");
            Err(Exception::throw_message(ctx, &message))
        }
        KeychainRead::NotFound => {
            log::warn!(
                "[plugin:{}] keychain read miss: service={}{}, error=ERROR_NOT_FOUND",
                plugin_id,
                service,
                suffix
            );
            Err(Exception::throw_message(
                ctx,
                "keychain item not found: ERROR_NOT_FOUND",
            ))
        }
        KeychainRead::Failed(error) => {
            log::warn!(
                "[plugin:{}] keychain read failed: service={}{}, error={}",
                plugin_id,
                service,
                suffix,
                error
            );
            Err(Exception::throw_message(
                ctx,
                &format!("keychain read failed: {}", error),
            ))
        }
        KeychainRead::Found(text) => {
            log::info!(
                "[plugin:{}] keychain read hit: service={}{}",
                plugin_id,
                service,
                suffix
            );
            Ok(text)
        }
    }
}

#[cfg(test)]
pub(crate) mod test_support {
    use windows::Win32::Security::Credentials::{
        CRED_FLAGS, CRED_PERSIST_SESSION, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredWriteW,
    };
    use windows::core::{HSTRING, PWSTR};

    pub(crate) const TEST_TARGET: &str = "OpenUsage Test:t0073";

    /// Writes a session-only fake credential. Never touches real targets.
    pub(crate) fn write_fake(target: &str, value: &[u8]) {
        assert!(target.starts_with("OpenUsage Test"), "test targets only");
        let mut target_w: Vec<u16> = target.encode_utf16().chain(Some(0)).collect();
        let mut blob = value.to_vec();
        let cred = CREDENTIALW {
            Flags: CRED_FLAGS(0),
            Type: CRED_TYPE_GENERIC,
            TargetName: PWSTR(target_w.as_mut_ptr()),
            CredentialBlobSize: blob.len() as u32,
            CredentialBlob: blob.as_mut_ptr(),
            Persist: CRED_PERSIST_SESSION,
            ..Default::default()
        };
        unsafe { CredWriteW(&cred, 0) }.expect("write fake credential");
    }

    pub(crate) fn delete_fake(target: &str) {
        assert!(target.starts_with("OpenUsage Test"), "test targets only");
        let _ = unsafe { CredDeleteW(&HSTRING::from(target), CRED_TYPE_GENERIC, None) };
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::{TEST_TARGET, delete_fake, write_fake};
    use super::*;

    #[test]
    fn whitelist_maps_agy_and_gh_targets() {
        assert_eq!(
            whitelisted_target("gemini", Some("antigravity")),
            Some("gemini:antigravity")
        );
        assert_eq!(
            whitelisted_target("gh:github.com", None),
            Some("gh:github.com:")
        );
    }

    #[test]
    fn whitelist_rejects_other_services_and_accounts() {
        for (service, account) in [
            ("Claude Code-credentials", None),
            ("Claude Code-credentials", Some("user")),
            ("Codex Auth", None),
            ("OpenUsage-copilot", None),
            ("gemini", None),
            ("gemini", Some("other")),
            ("gh:github.com", Some("someone")),
        ] {
            assert!(
                matches!(
                    read_generic_password(service, account),
                    KeychainRead::Unsupported
                ),
                "{service} / {account:?} must stay unsupported"
            );
        }
    }

    #[test]
    fn read_fake_target_found_then_not_found() {
        delete_fake(TEST_TARGET);
        write_fake(TEST_TARGET, b"  {\"token\":\"fake-value\"}\n");
        let found = read_generic_password("OpenUsage Test", Some("t0073"));
        delete_fake(TEST_TARGET);
        match found {
            KeychainRead::Found(text) => assert_eq!(text, "{\"token\":\"fake-value\"}"),
            _ => panic!("expected Found"),
        }
        assert!(matches!(
            read_generic_password("OpenUsage Test", Some("t0073")),
            KeychainRead::NotFound
        ));
    }

    #[test]
    fn account_log_suffix_redacts_account() {
        assert_eq!(account_log_suffix(None), "");
        let suffix = account_log_suffix(Some("antigravity"));
        assert!(!suffix.contains("antigravity"), "got: {suffix}");
        let line =
            super::super::redact_log_message(&format!("keychain read hit: service=gemini{suffix}"));
        assert!(!line.contains("antigravity"), "got: {line}");
    }

    #[test]
    fn js_read_allowlisted_only_and_writes_stay_unsupported() {
        use rquickjs::{Context, Runtime};
        const TARGET: &str = "OpenUsage Test:t0073-js";
        const SECRET: &str = "go-keyring-base64:ZmFrZS10MDA3My1zZWNyZXQ=";

        let rt = Runtime::new().expect("runtime");
        let ctx = Context::full(&rt).expect("context");
        ctx.with(|ctx| {
            let app_data = std::env::temp_dir();
            super::super::inject_host_api(&ctx, "test", &app_data, "0.0.0")
                .expect("inject host api");
            let eval = |js: &str| -> String {
                ctx.eval(format!(
                    "try {{ String({js}); }} catch (e) {{ 'ERR:' + String(e); }}"
                ))
                .expect("js eval")
            };
            let read_js = r#"__openusage_ctx.host.keychain.readGenericPassword("OpenUsage Test", "t0073-js")"#;

            delete_fake(TARGET);
            write_fake(TARGET, SECRET.as_bytes());
            let found = eval(read_js);
            delete_fake(TARGET);
            assert_eq!(found, SECRET);

            let missing = eval(read_js);
            assert!(missing.contains("keychain item not found"), "got: {missing}");
            assert!(!missing.contains(SECRET));

            for js in [
                r#"__openusage_ctx.host.keychain.readGenericPassword("Claude Code-credentials")"#,
                r#"__openusage_ctx.host.keychain.readGenericPassword("OpenUsage-copilot")"#,
                r#"__openusage_ctx.host.keychain.readGenericPasswordForCurrentUser("gemini")"#,
                r#"__openusage_ctx.host.keychain.writeGenericPassword("OpenUsage Test", "v")"#,
            ] {
                let out = eval(js);
                assert!(
                    out.contains("ctx.host.keychain is unsupported on windows"),
                    "{js} -> {out}"
                );
            }
        });
    }
}
