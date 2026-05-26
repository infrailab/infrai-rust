//! Canonical-JSON tests — byte-exact across all 8 SDKs.

use infrai::canonical::{content_hash_hex, idempotency_hash, to_canonical_string};
use serde_json::json;

#[test]
fn null() { assert_eq!(to_canonical_string(&json!(null)), "null\n"); }

#[test]
fn boolean() {
    assert_eq!(to_canonical_string(&json!(true)), "true\n");
    assert_eq!(to_canonical_string(&json!(false)), "false\n");
}

#[test]
fn number_int() { assert_eq!(to_canonical_string(&json!(42)), "42\n"); }

#[test]
fn number_neg() { assert_eq!(to_canonical_string(&json!(-7)), "-7\n"); }

#[test]
fn number_float() { assert_eq!(to_canonical_string(&json!(1.5)), "1.5\n"); }

#[test]
fn string_simple() { assert_eq!(to_canonical_string(&json!("hi")), "\"hi\"\n"); }

#[test]
fn string_escape_quote() { assert_eq!(to_canonical_string(&json!("\"q\"")), "\"\\\"q\\\"\"\n"); }

#[test]
fn string_escape_newline() { assert_eq!(to_canonical_string(&json!("a\nb")), "\"a\\nb\"\n"); }

#[test]
fn string_escape_tab() { assert_eq!(to_canonical_string(&json!("a\tb")), "\"a\\tb\"\n"); }

#[test]
fn string_unicode_keeps_chars() { assert_eq!(to_canonical_string(&json!("héllo")), "\"héllo\"\n"); }

#[test]
fn string_low_control() {
    assert_eq!(to_canonical_string(&json!("\u{0001}")), "\"\\u0001\"\n");
}

#[test]
fn empty_array() { assert_eq!(to_canonical_string(&json!([])), "[]\n"); }

#[test]
fn array_keeps_order() {
    assert_eq!(to_canonical_string(&json!([3, 1, 2])), "[3,1,2]\n");
}

#[test]
fn array_no_extra_ws() {
    assert_eq!(to_canonical_string(&json!([1, "x", true, null])), "[1,\"x\",true,null]\n");
}

#[test]
fn object_empty() { assert_eq!(to_canonical_string(&json!({})), "{}\n"); }

#[test]
fn object_sort() {
    assert_eq!(to_canonical_string(&json!({"b":1,"a":2})), "{\"a\":2,\"b\":1}\n");
}

#[test]
fn object_deep_sort() {
    let v = json!({"z":{"b":1,"a":[2,1]},"a":3});
    assert_eq!(to_canonical_string(&v), "{\"a\":3,\"z\":{\"a\":[2,1],\"b\":1}}\n");
}

#[test]
fn trailing_newline_present() {
    let cases = vec![
        json!(null), json!(true), json!(42), json!("x"),
        json!([]), json!({}), json!({"a": 1}),
    ];
    for v in cases {
        let s = to_canonical_string(&v);
        assert!(s.ends_with('\n'), "missing LF: {:?}", s);
        assert!(!s.ends_with("\n\n"), "double LF: {:?}", s);
    }
}

#[test]
fn content_hash_is_hex_64() {
    let h = content_hash_hex(&json!({"x":1}));
    assert_eq!(h.len(), 64);
    assert!(h.chars().all(|c| c.is_ascii_hexdigit()));
}

#[test]
fn content_hash_key_order_insensitive() {
    let a = content_hash_hex(&json!({"a":1,"b":2,"c":[3]}));
    let b = content_hash_hex(&json!({"c":[3],"b":2,"a":1}));
    assert_eq!(a, b);
}

#[test]
fn idempotency_hash_changes_with_capability() {
    let a = idempotency_hash("acc_1", "k_1", "ai_runtime.chat", "ff");
    let b = idempotency_hash("acc_1", "k_1", "email.send", "ff");
    assert_ne!(a, b);
}

#[test]
fn idempotency_hash_changes_with_content() {
    let a = idempotency_hash("acc_1", "k_1", "x", "aa");
    let b = idempotency_hash("acc_1", "k_1", "x", "bb");
    assert_ne!(a, b);
}

#[test]
fn idempotency_hash_stable_inputs() {
    let h = idempotency_hash("acc_1", "k_1", "cap", "deadbeef");
    assert_eq!(h.len(), 64);
}
