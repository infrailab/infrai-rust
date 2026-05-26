# Changelog

All notable changes to `infrai` (Rust crate) — keepachangelog.com format.

## [Unreleased] — 2026-05-24 (R9 archival)

### Removed
- `deploy` / `db` / `auth` module façades — archived to `archive/phase3-candidates/`
  as **Phase 3 candidates**. GA surface = 14 business modules.

### Changed
- Active SSOT counts: **267** error codes / **98** enums (previously advertised as
  273 / 110). Per the "errors never deleted" axiom the generated catalog may embed
  archived code strings; the active registry count is 267.

> Note: the `[0.2.0]` entry below is a point-in-time snapshot (2026-05-23) kept
> verbatim for audit. The counts/modules above supersede it.

## [0.2.0] — 2026-05-23

### Added
- Full async client (`Client`, `ClientBuilder`, `ClientConfig`) over `reqwest`.
- 18 module façades: `ai_runtime`, `email`, `sms`, `pdf`, `image_process`,
  `captcha`, `realtime`, `storage`, `webhook`, `cron`, `queue`, `flag`,
  `error_track`, `kv`, `deploy`, `db`, `auth`, `analytics`.
- `ChatBuilder` with fluent `.system() / .user() / .assistant() / .temperature()`
  / `.max_tokens()` / `.stream()`.
- `infrai::canonical` — byte-exact JSON serializer + `content_hash_hex`
  + `idempotency_hash`. Interoperable with the Python / TS / Go SDKs.
- `infrai::byok::ByokCredential` with 20 vendor providers.
- `infrai::streaming::ChunkStream` (SSE) via `eventsource-stream`.
- 110 enums mirrored from `infrai-spec/enums/*.yaml`.
- 273 error codes mirrored from `infrai-spec/errors/registry.yaml` plus
  `RETRY_POLICY_DEFAULT`.
- `Idempotency-Key` auto-assignment for every write request.
- Retry policy with exponential backoff + ±20 % jitter, capped at
  `max_delay_ms`, gated on the registry's `retryable` flag.
- 80+ unit / integration tests.
- 8 runnable examples under `examples/`.

### Changed
- MSRV bumped to **1.76** (required by `reqwest 0.12` + `eventsource-stream`).

## [0.0.0] — 2026-04-01

- Placeholder release reserving the `infrai` crate name on crates.io.
