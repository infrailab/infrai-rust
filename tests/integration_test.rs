//! Integration tests — client builder, idempotency, BYOK, enums.

use infrai::byok::{ByokCredential, ByokProvider};
use infrai::{new_idempotency_key, Client, InfraiError};

#[test]
fn version_string() {
    assert_eq!(infrai::VERSION, "0.2.0");
}

#[test]
fn builder_requires_api_key() {
    match Client::builder().build() {
        Err(InfraiError::Config(_)) => {}
        _ => panic!("expected Config error"),
    }
}

#[test]
fn builder_happy_path() {
    let c = Client::builder().api_key("sk_test").build().expect("ok");
    assert_eq!(c.config().base_url, "https://api.infrai.com");
}

#[test]
fn builder_custom_base_url() {
    let c = Client::builder()
        .api_key("sk_test")
        .base_url("http://localhost:8080")
        .build()
        .unwrap();
    assert_eq!(c.config().base_url, "http://localhost:8080");
}

#[test]
fn client_is_clone() {
    let c1 = Client::builder().api_key("k").build().unwrap();
    let c2 = c1.clone();
    assert_eq!(c1.config().base_url, c2.config().base_url);
}

#[test]
fn idempotency_key_prefix() {
    let k = new_idempotency_key();
    assert!(k.starts_with("idem_"));
    assert!(k.len() > 10);
}

#[test]
fn idempotency_key_unique() {
    let mut s = std::collections::HashSet::new();
    for _ in 0..100 {
        assert!(s.insert(new_idempotency_key()));
    }
}

#[test]
fn byok_default_unset() {
    let c = Client::builder().api_key("k").build().unwrap();
    assert!(c.config().default_byok.is_none());
}

#[test]
fn byok_default_set() {
    let cred = ByokCredential::new(ByokProvider::Openai, "sk-x");
    let c = Client::builder().api_key("k").default_byok(cred).build().unwrap();
    assert!(c.config().default_byok.is_some());
}

#[test]
fn debug_redacts_api_key() {
    let c = Client::builder().api_key("super_secret").build().unwrap();
    let s = format!("{c:?}");
    assert!(!s.contains("super_secret"));
}

#[test]
fn module_accessors_all_present() {
    let c = Client::builder().api_key("k").build().unwrap();
    // Just touching every accessor — they should compile + run without panic.
    let _ = c.ai_runtime();
    let _ = c.email();
    let _ = c.sms();
    let _ = c.pdf();
    let _ = c.image_process();
    let _ = c.captcha();
    let _ = c.realtime();
    let _ = c.cron();
    let _ = c.flag();
    let _ = c.error_track();
    // deploy / db / auth archived 2026-05-24 (R9 — Phase 3 candidates).
    let _ = c.analytics();
}

#[test]
fn enums_smoke() {
    use infrai::enums::*;
    assert_eq!(serde_json::to_string(&AccountKind::Anonymous).unwrap(), "\"anonymous\"");
    assert_eq!(serde_json::to_string(&AccountStatus::Active).unwrap(), "\"active\"");
}

#[test]
fn enums_roundtrip() {
    use infrai::enums::AccountStatus;
    let s = serde_json::to_string(&AccountStatus::Frozen).unwrap();
    let back: AccountStatus = serde_json::from_str(&s).unwrap();
    assert_eq!(back, AccountStatus::Frozen);
}
