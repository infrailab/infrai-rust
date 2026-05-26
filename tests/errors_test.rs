//! Error-registry tests.

use infrai::{error_registry, is_registered, lookup, InfraiError, ERROR_CODES, RETRY_POLICY_DEFAULT};

#[test]
fn at_least_273_codes() {
    assert!(ERROR_CODES.len() >= 273, "got {}", ERROR_CODES.len());
}

#[test]
fn registry_codes_match_const() {
    let reg = infrai::error_registry();
    assert_eq!(reg.len(), ERROR_CODES.len());
    for (i, spec) in reg.iter().enumerate() {
        assert_eq!(spec.code, ERROR_CODES[i]);
    }
}

#[test]
fn every_retryable_has_backoff() {
    for spec in error_registry() {
        if spec.retryable {
            assert!(
                spec.backoff.is_some(),
                "code {} is retryable but has no backoff strategy",
                spec.code
            );
        }
    }
}

#[test]
fn no_duplicate_codes() {
    use std::collections::HashSet;
    let mut s = HashSet::new();
    for c in ERROR_CODES {
        assert!(s.insert(*c), "duplicate code {c}");
    }
}

#[test]
fn http_status_in_range() {
    for spec in error_registry() {
        assert!((400..600).contains(&spec.http_status), "{}", spec.code);
    }
}

#[test]
fn lookup_known() {
    let s = lookup("INVALID_ARGUMENT").expect("should exist");
    assert_eq!(s.http_status, 400);
    assert!(!s.retryable);
}

#[test]
fn lookup_unknown() { assert!(lookup("NOT_A_REAL_CODE").is_none()); }

#[test]
fn is_registered_true() { assert!(is_registered("INVALID_ARGUMENT")); }

#[test]
fn is_registered_false() { assert!(!is_registered("BOGUS")); }

#[test]
fn retry_policy_default_sane() {
    let d = &RETRY_POLICY_DEFAULT;
    assert!(d.max_attempts >= 1);
    assert!(d.initial_delay_ms >= 1);
    assert!(d.max_delay_ms >= d.initial_delay_ms);
}

#[test]
fn infrai_error_retryable_api() {
    let e = InfraiError::Api {
        module: "x".into(),
        code: "VENDOR_TIMEOUT".into(),
        http_status: 504,
        retryable: true,
        message: "".into(),
        request_id: None,
        retry_after_ms: None,
    };
    assert!(e.is_retryable());
    assert_eq!(e.code(), Some("VENDOR_TIMEOUT"));
    assert_eq!(e.http_status(), Some(504));
}

#[test]
fn infrai_error_invalid_input_not_retryable() {
    let e = InfraiError::InvalidInput("x".into());
    assert!(!e.is_retryable());
    assert!(e.code().is_none());
}

#[test]
fn infrai_error_network_is_retryable() {
    assert!(InfraiError::Network("dns".into()).is_retryable());
}

#[test]
fn infrai_error_unknown_code_carries_code() {
    let e = InfraiError::UnknownCode { code: "MYSTERY".into() };
    assert_eq!(e.code(), Some("MYSTERY"));
}

#[test]
fn registry_contains_phase1_codes() {
    for c in &[
        "INVALID_ARGUMENT", "UNAUTHORIZED", "RATE_LIMIT_USER", "VENDOR_DOWN",
        "INSUFFICIENT_CREDIT", "INTERNAL_ERROR", "STREAM_INTERRUPTED",
    ] {
        assert!(is_registered(c), "{c}");
    }
}
