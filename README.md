# infrai (Rust)

Unified online infrastructure SDK for the AI-agent era. **One key, one wallet,
one bill** across the 14 GA business modules:

| Group | Modules |
|---|---|
| **AI & content** | `ai_runtime`, `ai_video`, `pdf`, `image_process`, `realtime` |
| **Messaging** | `email`, `sms` |
| **Integrity** | `captcha` |
| **Storage & billing** | `storage`, `billing` |
| **Ops** | `scheduling`, `observability`, `analytics`, `public_url` |

> `auth` / `db` / `deploy` are not part of the current GA surface.

## Install

```toml
[dependencies]
infrai = "0.2"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Quick start

```rust
#[tokio::main]
async fn main() -> Result<(), infrai::InfraiError> {
    let client = infrai::Client::builder()
        .api_key(std::env::var("INFRAI_API_KEY").unwrap())
        .build()?;

    let resp = client.ai_runtime()
        .chat()
        .model("gpt-4o-mini")
        .user("Hello, infrai!")
        .send()
        .await?;
    println!("{:?}", resp);
    Ok(())
}
```

## Features

- **Async-first** (`tokio` + `reqwest` + `futures`).
- **Byte-exact canonical JSON** in `infrai::canonical` — interoperable with all 8 SDKs.
- **267 server-side error codes** baked in (`ErrorCode`, `ErrorSpec`, `error_registry()`). Per the "errors never deleted" axiom the generated catalog may still embed archived code strings; the active SSOT count is 267.
- **98 enums** mirrored from `infrai-spec/enums/*.yaml` (closed/open/state-machine/ordered).
- **Idempotency-Key auto-UUID** on every write; opt-out by passing your own.
- **Streaming** via `infrai::streaming::ChunkStream` (SSE + JSON delta).
- **BYOK** — attach a vendor API key via `default_byok()` or per-request header.
- **Retry** with exponential backoff + jitter, codes filtered through the registry.
- **Thread-safe**: `Client` is `Clone + Send + Sync` and holds zero mutable state.

## Examples

See `examples/`:

- `basic_chat.rs` — one-shot LLM completion
- `stream_chat.rs` — SSE stream demo
- `upload_image.rs` — `image_process` pipeline
- `send_email.rs` — transactional email
- `byok_setup.rs` — attach a BYOK credential
- `tokio_app.rs` — 4-module concurrent fan-out
- `webhook_handler.rs` — verify webhook signatures with `canonical`
- `canonical_demo.rs` — canonical JSON + idempotency hash

Run any with: `cargo run --example basic_chat`.

## Thread safety

`Client` is **safe to share across threads / tasks**. Internally it wraps an
`Arc` containing an immutable `ClientConfig` and a `reqwest::Client` (also
internally cloneable + async-shareable). The SDK keeps **zero mutable state**.

## Generated artifacts

`src/enums/mod.rs` and `src/_generated_errors.rs` are **machine-generated** from
`infrai-spec/enums/*.yaml` and `infrai-spec/errors/registry.yaml`. Re-run the
generator from the spec repo if you need to refresh:

```bash
python3 infrai-spec/codegen/generate.py --langs rust
```

## License

MIT.
