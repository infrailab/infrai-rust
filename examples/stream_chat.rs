//! Example: stream a chat completion as SSE chunks.
//!
//! Demonstrates how a downstream app can iterate `infrai::streaming::ChunkStream`.
//! Because this example doesn't hit a real server, it just prints the canonical
//! request body that *would* be sent.

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("INFRAI_API_KEY").unwrap_or_else(|_| "sk_test".into());
    let client = infrai::Client::builder().api_key(api_key).build()?;

    let builder = client
        .ai_runtime()
        .chat()
        .model("claude-3-7-sonnet")
        .user("Write a haiku about Rust.")
        .stream(true);

    let body = builder.build_body();
    println!("would POST /v1/ai/chat/completions with:");
    println!("{}", infrai::canonical::to_canonical_string(&body));

    // In a real run:
    //   let mut stream: ChunkStream = ...; while let Some(chunk) = stream.next().await { ... }
    Ok(())
}
