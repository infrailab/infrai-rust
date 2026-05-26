// Fixture replay runner — GAP-B framework skeleton (P2.5).
//
// Status: SKELETON ONLY. The Python + TypeScript replay runners are the two
// complete implementations for Round-1 (see infrai-sdk-packages/{python,
// typescript} + scripts/verify-replay-cross-lang.sh). Go/Rust/Java replay is
// deferred to Phase 2.5 per RCFIX-6.
//
// Contract this runner MUST implement (P2_04 §11.2 / §16.4):
//   1. Load a fixture from infrai-spec/fixtures/replay/*.json.
//   2. Inject the wire-boundary body via ReplayTransport::from_fixture(...).
//      The Rust SDK is a gateway-client family -> feed `gateway_response`.
//   3. Run client.ai.chat(req).await.
//   4. Serialize the canonical Result, mask the §11.4 volatile fields
//      (request_id / trace_id / timestamp / latency_ms / client_version /
//       client_lang / cost_usd / cost_cny / cost_breakdown).
//   5. Byte-compare the masked shared surface (content / finish_reason /
//      usage / metadata.{vendor,vendor_region,markup_pct,cache_layer,
//      entry_form}) against `expected_canonical_result`.
//   6. markup_pct -> fixed 8-place decimal string (avoids float/int drift).
//
// Cross-language consensus: the masked shared canonical MUST byte-match the
// Python + TS emitters for the same fixture.

#[test]
#[ignore = "GAP-B: Rust fixture replay runner deferred to Phase 2.5 (Python+TS complete this round)"]
fn replay_fixtures() {
    // Skeleton — see module-level contract above.
}
