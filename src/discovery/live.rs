//! `discovery::live` — the LIVE-FIRST §13.5 dynamic layer.
//!
//! This is the runtime companion to the pure, embedded [`super`] (static) surface.
//! The static module reads the *stable shape* (capability ids, method/path, the
//! param FIELD STRUCTURE, examples, errors) from the vendored
//! `manifest.json` — but it HARDCODES `availability`/`regions` and carries NO
//! current vendor/model info. The edge now serves a **dynamic** layer that knows
//! the CURRENT availability, the CURRENT active vendors per capability (overlaid
//! into the params `vendor` enum), and the regions those vendors cover.
//!
//! These methods are **live-first**: they GET the edge's PUBLIC discovery
//! meta-endpoints and, on any reachability failure (network / non-2xx other than
//! 404 / non-JSON / missing-shape body), fall back to the embedded static
//! manifest — returning a struct that is ALWAYS labelled with a
//! [`source`](DiscoverySource) marker so a stale vendor/availability snapshot is
//! never presented as current. A live `404` for a capability detail is an honest
//! "unknown capability" answer (NOT an unreachable edge) and surfaces as
//! [`InfraiError::InvalidInput`] with suggestions — it does **not** fall back.
//!
//! ```no_run
//! # async fn run() -> Result<(), infrai::InfraiError> {
//! let client = infrai::Client::builder().api_key("sk_live_x").build()?;
//! let params = client.discover_params("ai.chat").await?;
//! // params.source is "live" when the edge answered, "static-fallback" offline.
//! println!("{} vendors live: {:?}", params.source, params.schema);
//! # Ok(()) }
//! ```
//!
//! ## Endpoint contract (PUBLIC — no key required; Bearer sent if present)
//! * `GET {base}/v1/discovery` → `{version, generated_at, capabilities:[{id,
//!   module, namespace, method, path, available, regions, vendors}]}`
//! * `GET {base}/v1/discovery/{capability}` → `{id, module, namespace, action,
//!   method, path, idempotent, available, vendors, regions, params(JSON Schema
//!   w/ live `vendor` enum), errors, examples, models_tracked, params_note?}`
//! * Both MAY be wrapped in a `{ok, data, ...}` envelope — handled transparently.
//!
//! ## Testability without a real edge
//! Every live method funnels through a [`DiscoveryFetcher`] trait (one `fetch(&self,
//! path) -> Result<FetchOutcome, ..>` method). The client's real implementation is
//! reqwest-backed ([`ReqwestFetcher`]); unit tests inject a canned fetcher so the
//! live-vs-fallback branching is exercised with **no socket**.

#![allow(clippy::module_name_repetitions)]

use super::{manifest, unknown, Capability};
use crate::errors::InfraiError;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::time::Duration;

/// Default short timeout so an unreachable edge falls back fast.
pub const LIVE_TIMEOUT: Duration = Duration::from_millis(2500);

/// The human note attached to any `static-fallback` projection.
pub const FALLBACK_NOTE: &str = "offline — showing the stable shape from the bundled manifest; \
     connect to the edge for current vendors / availability";

/// Which surface answered a live-first projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DiscoverySource {
    /// The edge's dynamic discovery endpoint answered.
    Live,
    /// The edge was unreachable; the embedded static manifest was used.
    StaticFallback,
}

impl DiscoverySource {
    /// The wire string (`"live"` / `"static-fallback"`).
    pub fn as_str(self) -> &'static str {
        match self {
            DiscoverySource::Live => "live",
            DiscoverySource::StaticFallback => "static-fallback",
        }
    }
}

impl std::fmt::Display for DiscoverySource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

// --------------------------------------------------------------------------- //
// the injectable fetcher (makes live-first testable without a real socket)    //
// --------------------------------------------------------------------------- //

/// The outcome of one fetch against a discovery meta-endpoint.
///
/// Distinguishes the three live posture classes that drive branching:
/// a usable 2xx JSON body, a definitive `404` (unknown — do NOT fall back), and
/// everything else (unreachable / 5xx / other-4xx / non-JSON → fall back).
#[derive(Debug, Clone)]
pub enum FetchOutcome {
    /// 2xx with a decoded JSON body (already unwrapped from any `{ok,data}`).
    Json(Value),
    /// The edge answered `404` — a definitive "unknown capability".
    NotFound,
    /// Unreachable / 5xx / other-4xx / non-JSON — trigger the static fallback.
    Unreachable(String),
}

/// How a live discovery projection sources its bytes. Implementors GET the edge.
///
/// The trait exists so the live-first branching can be unit-tested by injecting a
/// canned fetcher — no real socket required. The production path is
/// [`ReqwestFetcher`] (built from the client's transport).
#[cfg_attr(test, allow(dead_code))]
pub trait DiscoveryFetcher {
    /// GET `path` (e.g. `/v1/discovery` or `/v1/discovery/ai.chat`).
    fn fetch(&self, path: &str) -> FetchOutcome;
}

/// Unwrap the optional `{ok, data, ...}` envelope around a discovery doc.
///
/// Returns the inner `data` on a success envelope; the body unchanged when the
/// edge serves the doc bare; and the body unchanged for an `{ok:false}` error
/// envelope (the caller inspects status, not this).
pub(crate) fn unwrap_envelope(body: Value) -> Value {
    if let Value::Object(ref m) = body {
        if m.contains_key("ok") {
            if m.get("ok") == Some(&Value::Bool(false)) {
                return body;
            }
            if let Some(data) = m.get("data") {
                return data.clone();
            }
        }
    }
    body
}

// --------------------------------------------------------------------------- //
// result structs (each carries the source marker)                            //
// --------------------------------------------------------------------------- //

/// Result of [`Client::discover_params`](crate::Client::discover_params): the params
/// JSON Schema for a capability, with the live `vendor` enum when the edge answered.
#[derive(Debug, Clone, serde::Serialize)]
pub struct LiveParams {
    pub id: String,
    /// The params JSON Schema (empty object when none published — honest).
    pub schema: Value,
    pub source: DiscoverySource,
    /// Human note, set only on `static-fallback`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Result of [`Client::discover_help`](crate::Client::discover_help): a structured
/// signature for a capability, merged live-over-static.
#[derive(Debug, Clone, serde::Serialize)]
pub struct LiveHelp {
    pub id: String,
    pub namespace: String,
    pub action: String,
    pub module: String,
    pub method: String,
    pub path: String,
    pub idempotent: bool,
    pub availability: String,
    pub regions: Vec<String>,
    pub summary: String,
    pub has_params: bool,
    pub required: Vec<String>,
    pub optional: Vec<String>,
    pub available_langs: Vec<String>,
    pub errors: Vec<String>,
    /// Live-only: current availability flag (present only when the edge answered).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available: Option<bool>,
    /// Live-only: the CURRENT active vendors (present only when the edge answered).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendors: Option<Vec<String>>,
    pub source: DiscoverySource,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Set when no structured params are published.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
}

/// One row in [`LiveModules`].
#[derive(Debug, Clone, serde::Serialize)]
pub struct LiveModuleSummary {
    pub module: String,
    pub capabilities: Vec<String>,
    pub availability: String,
    pub regions: Vec<String>,
}

/// Result of [`Client::discover_modules`](crate::Client::discover_modules): every
/// capability grouped by module, with the source marker.
#[derive(Debug, Clone, serde::Serialize)]
pub struct LiveModules {
    pub modules: Vec<LiveModuleSummary>,
    pub source: DiscoverySource,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

// --------------------------------------------------------------------------- //
// the merge / projection engine (pure — shared by live + fallback, testable)  //
// --------------------------------------------------------------------------- //

/// A resolved capability detail as it flows through projection. Both the LIVE
/// path and the static fallback normalize to one merged JSON object (the static
/// [`Capability`] is re-serialized in [`fallback_entry`]), so the projections
/// read a single shape.
struct Entry(Value);

impl Entry {
    fn get_str(&self, key: &str) -> String {
        self.0
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    }
}

/// Backfill the stable fields a live detail does not return, from the static entry,
/// and overlay the live params (with its current `vendor` enum) over the static
/// schema's structure when the live params omit a field. Returns a synthetic JSON
/// object with the merged facts so the projections read one shape.
fn merge_live_over_static(live: &Value, static_entry: Option<&Capability>) -> Value {
    let mut merged: Map<String, Value> = match live {
        Value::Object(m) => m.clone(),
        _ => Map::new(),
    };
    let s = static_entry;

    // Stable fields the live detail never returns.
    let backfill_str = |m: &mut Map<String, Value>, key: &str, val: String| {
        let absent = m
            .get(key)
            .map(|v| v.as_str().map(str::is_empty).unwrap_or(false) || v.is_null())
            .unwrap_or(true);
        if absent {
            m.insert(key.to_string(), Value::String(val));
        }
    };
    if let Some(c) = s {
        backfill_str(&mut merged, "availability", c.availability.clone());
        backfill_str(&mut merged, "summary", c.summary.clone());
        backfill_str(&mut merged, "namespace", c.namespace.clone());
        backfill_str(&mut merged, "action", c.action.clone());
        backfill_str(&mut merged, "module", c.module.clone());

        // examples / errors: live carries them today, but backfill static when absent.
        let examples_empty = merged
            .get("examples")
            .map(|v| v.as_object().map(Map::is_empty).unwrap_or(true))
            .unwrap_or(true);
        if examples_empty {
            let ex: Map<String, Value> = c
                .examples
                .iter()
                .map(|(k, v)| (k.clone(), Value::String(v.clone())))
                .collect();
            merged.insert("examples".to_string(), Value::Object(ex));
        }
        let errors_empty = merged
            .get("errors")
            .map(|v| v.as_array().map(Vec::is_empty).unwrap_or(true))
            .unwrap_or(true);
        if errors_empty {
            merged.insert(
                "errors".to_string(),
                Value::Array(c.errors.iter().cloned().map(Value::String).collect()),
            );
        }
        // params: live wins (carries the current vendor enum); backfill the static
        // structure only when the live detail published none.
        let params_empty = merged
            .get("params")
            .map(|v| v.as_object().map(Map::is_empty).unwrap_or(true))
            .unwrap_or(true);
        if params_empty && c.has_params() {
            merged.insert("params".to_string(), c.params.clone());
        }
    }
    Value::Object(merged)
}

/// Pull `(required, optional)` property-name lists out of a params JSON Schema,
/// preserving schema order with required-first.
fn split_params(params: &Value) -> (Vec<String>, Vec<String>) {
    let props: Vec<String> = params
        .get("properties")
        .and_then(Value::as_object)
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    let required: Vec<String> = params
        .get("required")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    let mut req_in_order: Vec<String> = props
        .iter()
        .filter(|p| required.contains(p))
        .cloned()
        .collect();
    for r in &required {
        if !props.contains(r) {
            req_in_order.push(r.clone());
        }
    }
    let optional: Vec<String> = props
        .into_iter()
        .filter(|p| !required.contains(p))
        .collect();
    (req_in_order, optional)
}

fn params_is_nonempty(params: &Value) -> bool {
    params.as_object().map(|m| !m.is_empty()).unwrap_or(false)
}

/// Project a merged [`Entry`] into [`LiveParams`].
fn project_params(id: &str, entry: &Entry, source: DiscoverySource) -> LiveParams {
    let schema = entry
        .0
        .get("params")
        .cloned()
        .unwrap_or(Value::Object(Map::new()));
    LiveParams {
        id: id.to_string(),
        schema: if schema.is_object() {
            schema
        } else {
            Value::Object(Map::new())
        },
        source,
        note: (source == DiscoverySource::StaticFallback).then(|| FALLBACK_NOTE.to_string()),
    }
}

/// Project a merged [`Entry`] into [`LiveHelp`].
fn project_help(id: &str, entry: &Entry, source: DiscoverySource) -> LiveHelp {
    let v = &entry.0;
    let params = v
        .get("params")
        .cloned()
        .unwrap_or(Value::Object(Map::new()));
    let mut examples_langs: Vec<String> = v
        .get("examples")
        .and_then(Value::as_object)
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    examples_langs.sort();
    let errors: Vec<String> = v
        .get("errors")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    // `available` / `vendors` are LIVE-only fields; the re-serialized static entry
    // carries neither, so these stay `None` on the fallback path.
    let available = v.get("available").and_then(Value::as_bool);
    let vendors: Option<Vec<String>> = v.get("vendors").and_then(Value::as_array).map(|a| {
        a.iter()
            .filter_map(|x| x.as_str().map(String::from))
            .collect()
    });
    let idempotent = v
        .get("idempotent")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let regions: Vec<String> = v
        .get("regions")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    let params_note = v
        .get("params_note")
        .and_then(Value::as_str)
        .map(String::from);

    let (required, optional) = split_params(&params);
    let has_params = params_is_nonempty(&params);
    let mut help = LiveHelp {
        id: id.to_string(),
        namespace: entry.get_str("namespace"),
        action: entry.get_str("action"),
        module: entry.get_str("module"),
        method: entry.get_str("method"),
        path: entry.get_str("path"),
        idempotent,
        availability: {
            let a = entry.get_str("availability");
            if a.is_empty() {
                "ga".to_string()
            } else {
                a
            }
        },
        regions,
        summary: entry.get_str("summary"),
        has_params,
        required,
        optional,
        available_langs: examples_langs,
        errors,
        available,
        vendors,
        source,
        note: (source == DiscoverySource::StaticFallback).then(|| FALLBACK_NOTE.to_string()),
        hint: None,
    };
    if !has_params {
        help.hint = Some(params_note.unwrap_or_else(|| {
            format!("no structured params published yet; see examples for {id} / the docs")
        }));
    }
    help
}

/// Availability rank so a module rollup reports the *weakest* tier.
fn availability_rank(a: &str) -> u8 {
    match a {
        "experimental" => 0,
        "alpha" => 1,
        "beta" | "preview" => 2,
        _ => 3,
    }
}

/// Build [`LiveModules`] from the live index doc (`{capabilities:[...]}`),
/// merging static `availability` (the live index omits it).
fn modules_from_live_index(doc: &Value) -> LiveModules {
    let static_by_id: BTreeMap<&str, &Capability> = manifest()
        .capabilities
        .iter()
        .map(|c| (c.id.as_str(), c))
        .collect();
    let empty = Vec::new();
    let caps = doc
        .get("capabilities")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let mut grouped: BTreeMap<String, LiveModuleSummary> = BTreeMap::new();
    for c in caps {
        let id = c
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let module = c
            .get("module")
            .and_then(Value::as_str)
            .unwrap_or("(unknown)")
            .to_string();
        // live index has no `availability` — pull it from the stable shape.
        let avail = static_by_id
            .get(id.as_str())
            .map(|s| s.availability.clone())
            .unwrap_or_else(|| "ga".to_string());
        let regions: Vec<String> = c
            .get("regions")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        let entry = grouped
            .entry(module.clone())
            .or_insert_with(|| LiveModuleSummary {
                module,
                capabilities: Vec::new(),
                availability: avail.clone(),
                regions: Vec::new(),
            });
        entry.capabilities.push(id);
        if availability_rank(&avail) < availability_rank(&entry.availability) {
            entry.availability = avail;
        }
        for r in regions {
            if !entry.regions.contains(&r) {
                entry.regions.push(r);
            }
        }
    }
    let modules = grouped
        .into_values()
        .map(|mut m| {
            m.capabilities.sort();
            m.regions.sort();
            m
        })
        .collect();
    LiveModules {
        modules,
        source: DiscoverySource::Live,
        note: None,
    }
}

/// Build [`LiveModules`] from the embedded static manifest (the fallback path).
fn modules_static() -> LiveModules {
    let modules = super::modules()
        .into_iter()
        .map(|m| LiveModuleSummary {
            module: m.module,
            capabilities: m.capabilities,
            availability: m.availability,
            regions: m.regions,
        })
        .collect();
    LiveModules {
        modules,
        source: DiscoverySource::StaticFallback,
        note: Some(FALLBACK_NOTE.to_string()),
    }
}

// --------------------------------------------------------------------------- //
// the fetcher-driven engine (live-first, with the static fallback)            //
// --------------------------------------------------------------------------- //

/// LIVE-first single-capability resolution: GET `/v1/discovery/{id}`, merge over
/// the static entry; on a definitive 404 raise `unknown(id)`; on unreachable fall
/// back to the embedded static entry. The unknown-when-offline case also raises.
fn resolve_entry<F: DiscoveryFetcher + ?Sized>(
    fetcher: &F,
    id: &str,
) -> Result<(Value, DiscoverySource), InfraiError> {
    match fetcher.fetch(&format!("/v1/discovery/{id}")) {
        FetchOutcome::Json(body) => {
            let body = unwrap_envelope(body);
            // A bare error envelope or a body missing `id` is not a usable detail —
            // treat as unreachable and fall back (the edge served something odd).
            if body.get("id").and_then(Value::as_str).is_some() {
                let static_entry = manifest().capabilities.iter().find(|c| c.id == id);
                let merged = merge_live_over_static(&body, static_entry);
                return Ok((merged, DiscoverySource::Live));
            }
            // fall through to static fallback
            fallback_entry(id)
        }
        FetchOutcome::NotFound => Err(unknown(id)),
        FetchOutcome::Unreachable(_) => fallback_entry(id),
    }
}

/// Static fallback for a single capability (unknown → `Err(unknown(id))`).
fn fallback_entry(id: &str) -> Result<(Value, DiscoverySource), InfraiError> {
    let c = manifest()
        .capabilities
        .iter()
        .find(|c| c.id == id)
        .ok_or_else(|| unknown(id))?;
    // re-serialize the static capability so the projection reads one JSON shape.
    let v = serde_json::to_value(c).unwrap_or(Value::Null);
    Ok((v, DiscoverySource::StaticFallback))
}

/// `discover_params` engine — fetcher-driven so it is unit-testable without a socket.
pub(crate) fn run_params<F: DiscoveryFetcher + ?Sized>(
    fetcher: &F,
    id: &str,
) -> Result<LiveParams, InfraiError> {
    let (entry, source) = resolve_entry(fetcher, id)?;
    let e = Entry(entry);
    Ok(project_params(id, &e, source))
}

/// `discover_help` engine.
pub(crate) fn run_help<F: DiscoveryFetcher + ?Sized>(
    fetcher: &F,
    id: &str,
) -> Result<LiveHelp, InfraiError> {
    let (entry, source) = resolve_entry(fetcher, id)?;
    let e = Entry(entry);
    Ok(project_help(id, &e, source))
}

/// `discover_modules` engine — GET `/v1/discovery`, fall back to the static rollup.
pub(crate) fn run_modules<F: DiscoveryFetcher + ?Sized>(fetcher: &F) -> LiveModules {
    match fetcher.fetch("/v1/discovery") {
        FetchOutcome::Json(body) => {
            let doc = unwrap_envelope(body);
            if doc.get("capabilities").and_then(Value::as_array).is_some() {
                modules_from_live_index(&doc)
            } else {
                modules_static()
            }
        }
        // A 404 on the index is nonsensical; treat as unreachable → fall back.
        FetchOutcome::NotFound | FetchOutcome::Unreachable(_) => modules_static(),
    }
}

// --------------------------------------------------------------------------- //
// the reqwest-backed production fetcher                                       //
// --------------------------------------------------------------------------- //

/// The production [`DiscoveryFetcher`]: a real GET against the configured edge,
/// reusing the client's reqwest instance + base URL, sending the Bearer key only
/// when one is present (the discovery surface is PUBLIC). Blocks the calling
/// async task on a short ([`LIVE_TIMEOUT`]) request.
pub struct ReqwestFetcher {
    pub(crate) client: reqwest::Client,
    pub(crate) base_url: String,
    pub(crate) api_key: String,
    pub(crate) user_agent: String,
}

impl ReqwestFetcher {
    async fn fetch_async(&self, path: &str) -> FetchOutcome {
        let url = format!("{}{}", self.base_url.trim_end_matches('/'), path);
        let mut rb = self
            .client
            .get(&url)
            .header("User-Agent", &self.user_agent)
            .header("Accept", "application/json")
            .timeout(LIVE_TIMEOUT);
        // PUBLIC endpoint — send the key only when the client actually has one.
        if !self.api_key.is_empty() {
            rb = rb.bearer_auth(&self.api_key);
        }
        let resp = match rb.send().await {
            Ok(r) => r,
            Err(e) => return FetchOutcome::Unreachable(format!("{e}")),
        };
        let status = resp.status();
        if status.as_u16() == 404 {
            return FetchOutcome::NotFound;
        }
        if !status.is_success() {
            return FetchOutcome::Unreachable(format!("edge {}", status.as_u16()));
        }
        let text = match resp.text().await {
            Ok(t) => t,
            Err(e) => return FetchOutcome::Unreachable(format!("body: {e}")),
        };
        match serde_json::from_str::<Value>(&text) {
            Ok(v) => FetchOutcome::Json(v),
            Err(_) => FetchOutcome::Unreachable("non-JSON discovery response".into()),
        }
    }
}

/// A one-shot fetcher holding an already-resolved `(path, outcome)`. The async
/// client methods `await` [`ReqwestFetcher::fetch_async`] FIRST (no runtime
/// nesting), then drive the pure, sync projection engine through this. Keeps the
/// engine sync + unit-testable while the only real I/O stays in the async caller.
pub(crate) struct PrefetchedFetcher {
    path: String,
    outcome: std::cell::RefCell<Option<FetchOutcome>>,
}

impl PrefetchedFetcher {
    pub(crate) fn new(path: impl Into<String>, outcome: FetchOutcome) -> Self {
        Self {
            path: path.into(),
            outcome: std::cell::RefCell::new(Some(outcome)),
        }
    }
}

impl DiscoveryFetcher for PrefetchedFetcher {
    fn fetch(&self, path: &str) -> FetchOutcome {
        if path == self.path {
            // Take the prefetched outcome; the engine asks for exactly one path.
            self.outcome
                .borrow_mut()
                .take()
                .unwrap_or_else(|| FetchOutcome::Unreachable("prefetched outcome consumed".into()))
        } else {
            FetchOutcome::Unreachable(format!("no prefetch for {path}"))
        }
    }
}

// --------------------------------------------------------------------------- //
// the async client-facing entry points (the only place real I/O happens)      //
// --------------------------------------------------------------------------- //

/// Live-first `params` for a capability. Awaits the edge once, then projects.
pub(crate) async fn fetch_params(
    fetcher: &ReqwestFetcher,
    id: &str,
) -> Result<LiveParams, InfraiError> {
    let path = format!("/v1/discovery/{id}");
    let outcome = fetcher.fetch_async(&path).await;
    run_params(&PrefetchedFetcher::new(path, outcome), id)
}

/// Live-first `help` for a capability.
pub(crate) async fn fetch_help(
    fetcher: &ReqwestFetcher,
    id: &str,
) -> Result<LiveHelp, InfraiError> {
    let path = format!("/v1/discovery/{id}");
    let outcome = fetcher.fetch_async(&path).await;
    run_help(&PrefetchedFetcher::new(path, outcome), id)
}

/// Live-first module rollup.
pub(crate) async fn fetch_modules(fetcher: &ReqwestFetcher) -> LiveModules {
    let outcome = fetcher.fetch_async("/v1/discovery").await;
    run_modules(&PrefetchedFetcher::new("/v1/discovery", outcome))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A canned fetcher — maps a path to a fixed [`FetchOutcome`]. Lets us exercise
    /// live-vs-fallback branching with NO real socket.
    struct CannedFetcher {
        outcomes: std::collections::HashMap<String, FetchOutcome>,
        default: FetchOutcome,
    }

    impl CannedFetcher {
        fn new(default: FetchOutcome) -> Self {
            Self {
                outcomes: std::collections::HashMap::new(),
                default,
            }
        }
        fn with(mut self, path: &str, outcome: FetchOutcome) -> Self {
            self.outcomes.insert(path.to_string(), outcome);
            self
        }
    }

    impl DiscoveryFetcher for CannedFetcher {
        fn fetch(&self, path: &str) -> FetchOutcome {
            self.outcomes
                .get(path)
                .cloned()
                .unwrap_or_else(|| self.default.clone())
        }
    }

    /// A live `ai.chat` detail whose params carry a CURRENT `vendor` enum — the
    /// thing the static manifest does NOT have (its vendor prop has no enum).
    fn live_ai_chat_detail() -> Value {
        serde_json::json!({
            "id": "ai.chat",
            "module": "ai-runtime",
            "namespace": "ai",
            "action": "chat",
            "method": "POST",
            "path": "/v1/ai/chat",
            "idempotent": true,
            "available": true,
            "regions": ["western", "china"],
            "vendors": ["openai", "anthropic", "deepseek"],
            "params": {
                "type": "object",
                "properties": {
                    "model": {"type": "string"},
                    "vendor": {
                        "type": ["string", "null"],
                        "enum": ["openai", "anthropic", "deepseek"],
                        "description": "Pin to a specific vendor; disables failover."
                    }
                },
                "required": ["model"]
            },
            "errors": ["RATE_LIMIT_USER"],
            "examples": {},
            "models_tracked": ["gpt-4o-mini", "claude-3-5-sonnet"]
        })
    }

    fn live_index() -> Value {
        serde_json::json!({
            "version": "v1",
            "generated_at": "2026-05-26T00:00:00Z",
            "capabilities": [
                {"id":"ai.chat","module":"ai-runtime","namespace":"ai","method":"POST",
                 "path":"/v1/ai/chat","available":true,"regions":["western","china"],
                 "vendors":["openai","anthropic"]},
                {"id":"ai.embed","module":"ai-runtime","namespace":"ai","method":"POST",
                 "path":"/v1/ai/embed","available":true,"regions":["western"],
                 "vendors":["openai"]}
            ]
        })
    }

    // ---- live path ---------------------------------------------------------- //

    #[test]
    fn params_live_reflects_current_vendor_enum() {
        let f = CannedFetcher::new(FetchOutcome::Unreachable("default".into())).with(
            "/v1/discovery/ai.chat",
            FetchOutcome::Json(live_ai_chat_detail()),
        );
        let res = run_params(&f, "ai.chat").unwrap();
        assert_eq!(res.source, DiscoverySource::Live);
        assert!(res.note.is_none(), "live result carries no fallback note");
        // the distinct live vendor enum is reflected — the static shape has none.
        let enum_vals = res.schema["properties"]["vendor"]["enum"]
            .as_array()
            .expect("live params carry a vendor enum");
        let vendors: Vec<&str> = enum_vals.iter().filter_map(Value::as_str).collect();
        assert_eq!(vendors, vec!["openai", "anthropic", "deepseek"]);
    }

    #[test]
    fn params_live_envelope_is_unwrapped() {
        let wrapped = serde_json::json!({"ok": true, "data": live_ai_chat_detail()});
        let f = CannedFetcher::new(FetchOutcome::Unreachable("d".into()))
            .with("/v1/discovery/ai.chat", FetchOutcome::Json(wrapped));
        let res = run_params(&f, "ai.chat").unwrap();
        assert_eq!(res.source, DiscoverySource::Live);
        assert!(res.schema["properties"]["vendor"]["enum"].is_array());
    }

    #[test]
    fn help_live_carries_vendors_and_available() {
        let f = CannedFetcher::new(FetchOutcome::Unreachable("d".into())).with(
            "/v1/discovery/ai.chat",
            FetchOutcome::Json(live_ai_chat_detail()),
        );
        let h = run_help(&f, "ai.chat").unwrap();
        assert_eq!(h.source, DiscoverySource::Live);
        assert_eq!(h.available, Some(true));
        assert_eq!(
            h.vendors.as_deref(),
            Some(
                &[
                    "openai".to_string(),
                    "anthropic".to_string(),
                    "deepseek".to_string()
                ][..]
            )
        );
        assert!(h.has_params);
        assert_eq!(h.required, vec!["model".to_string()]);
        // examples were empty in the live detail -> backfilled from static (ai.chat
        // ships examples in the manifest).
        assert!(
            h.available_langs.contains(&"rust".to_string()),
            "examples backfilled from static"
        );
    }

    #[test]
    fn modules_live_merges_static_availability() {
        let f = CannedFetcher::new(FetchOutcome::Unreachable("d".into()))
            .with("/v1/discovery", FetchOutcome::Json(live_index()));
        let m = run_modules(&f);
        assert_eq!(m.source, DiscoverySource::Live);
        assert!(m.note.is_none());
        let ai = m
            .modules
            .iter()
            .find(|x| x.module == "ai-runtime")
            .expect("ai-runtime present");
        assert!(ai.capabilities.contains(&"ai.chat".to_string()));
        assert!(ai.regions.contains(&"western".to_string()));
        // availability is NOT in the live index; it is merged from the stable shape.
        assert!(!ai.availability.is_empty());
    }

    // ---- fallback path ------------------------------------------------------ //

    #[test]
    fn params_unreachable_falls_back_to_static() {
        let f = CannedFetcher::new(FetchOutcome::Unreachable("connection refused".into()));
        let res = run_params(&f, "ai.chat").unwrap();
        assert_eq!(res.source, DiscoverySource::StaticFallback);
        assert_eq!(res.note.as_deref(), Some(FALLBACK_NOTE));
        // the static shape has a `vendor` prop but NO enum (the live distinction).
        assert!(res.schema["properties"]["vendor"].is_object());
        assert!(
            res.schema["properties"]["vendor"]["enum"].is_null(),
            "static fallback carries NO live vendor enum"
        );
    }

    #[test]
    fn help_unreachable_falls_back_to_static() {
        let f = CannedFetcher::new(FetchOutcome::Unreachable("timeout".into()));
        let h = run_help(&f, "ai.chat").unwrap();
        assert_eq!(h.source, DiscoverySource::StaticFallback);
        assert_eq!(h.note.as_deref(), Some(FALLBACK_NOTE));
        assert!(
            h.available.is_none(),
            "static has no live availability flag"
        );
        assert!(h.vendors.is_none(), "static has no live vendor list");
        assert!(h.available_langs.contains(&"rust".to_string()));
    }

    #[test]
    fn modules_unreachable_falls_back_to_static() {
        let f = CannedFetcher::new(FetchOutcome::Unreachable("dns".into()));
        let m = run_modules(&f);
        assert_eq!(m.source, DiscoverySource::StaticFallback);
        assert_eq!(m.note.as_deref(), Some(FALLBACK_NOTE));
        assert_eq!(m.modules.len(), super::super::modules().len());
    }

    #[test]
    fn non_json_2xx_falls_back() {
        // A 2xx body missing the expected shape (no `id`) is treated as unreachable.
        let f = CannedFetcher::new(FetchOutcome::Unreachable("d".into())).with(
            "/v1/discovery/ai.chat",
            FetchOutcome::Json(serde_json::json!({"unexpected": "shape"})),
        );
        let res = run_params(&f, "ai.chat").unwrap();
        assert_eq!(res.source, DiscoverySource::StaticFallback);
    }

    // ---- 404 → NotFound (NOT fallback) -------------------------------------- //

    #[test]
    fn live_404_is_unknown_not_fallback() {
        let f = CannedFetcher::new(FetchOutcome::Unreachable("d".into()))
            .with("/v1/discovery/ai.nope", FetchOutcome::NotFound);
        let err = run_params(&f, "ai.nope").unwrap_err();
        assert!(matches!(err, InfraiError::InvalidInput(_)));
        let msg = err.to_string();
        assert!(msg.contains("unknown capability"), "got: {msg}");
    }

    #[test]
    fn offline_unknown_capability_is_err() {
        // unreachable + a genuinely-unknown id -> static fallback can't find it ->
        // unknown error (mirrors the sync surface).
        let f = CannedFetcher::new(FetchOutcome::Unreachable("d".into()));
        let err = run_params(&f, "totally.bogus").unwrap_err();
        assert!(matches!(err, InfraiError::InvalidInput(_)));
    }

    #[test]
    fn source_serializes_kebab() {
        assert_eq!(
            serde_json::to_value(DiscoverySource::Live).unwrap(),
            Value::String("live".into())
        );
        assert_eq!(
            serde_json::to_value(DiscoverySource::StaticFallback).unwrap(),
            Value::String("static-fallback".into())
        );
    }
}
