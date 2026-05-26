//! Guard that src/routes.rs stays aligned with the SSOT
//! infrai-spec/gateway/routes.json. If GW-FIX regenerates the JSON, this fails
//! until the Rust table is regenerated — eliminating hand-written path drift.

use infrai::routes;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

fn load_ssot() -> Option<Value> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(root) = std::env::var("INFRAI_SPEC_ROOT") {
        candidates.push(PathBuf::from(root).join("gateway").join("routes.json"));
    }
    // rust/tests/ -> ../../../infrai-spec/gateway/routes.json
    candidates.push(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("infrai-spec")
            .join("gateway")
            .join("routes.json"),
    );
    for c in candidates {
        if let Ok(s) = fs::read_to_string(&c) {
            return serde_json::from_str(&s).ok();
        }
    }
    None
}

#[test]
fn route_table_matches_ssot() {
    let Some(doc) = load_ssot() else {
        eprintln!("routes.json not found; skipping SSOT guard");
        return;
    };
    let ssot = doc["routes"].as_object().expect("routes object");

    assert_eq!(
        ssot.len(),
        routes::ROUTES.len(),
        "route count: SSOT={}, Rust table={}",
        ssot.len(),
        routes::ROUTES.len()
    );

    for (cap, def) in ssot {
        let r = routes::get(cap).unwrap_or_else(|| panic!("missing capability {cap} in Rust table"));
        assert_eq!(r.method, def["method"].as_str().unwrap(), "{cap} method");
        assert_eq!(r.path, def["path"].as_str().unwrap(), "{cap} path");
        assert_eq!(r.idempotent, def["idempotent"].as_bool().unwrap(), "{cap} idempotent");
    }
}

#[test]
fn resolve_substitutes_path_params() {
    let (method, path) = routes::resolve("email.get", &[("id", "em_123")]);
    assert_eq!(method, "GET");
    assert_eq!(path, "/v1/email/em_123");

    let (_, p) = routes::resolve("ai.realtime.token", &[]);
    assert_eq!(p, "/v1/ai/realtime/token");
}
