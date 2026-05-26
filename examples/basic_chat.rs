//! Example: minimal chat completion.
//!
//! ```bash
//! INFRAI_API_KEY=sk_live_xxx cargo run --example basic_chat
//! ```

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("INFRAI_API_KEY").unwrap_or_else(|_| "sk_test".into());
    let client = infrai::Client::builder().api_key(api_key).build()?;

    let resp = client
        .ai_runtime()
        .chat()
        .model("gpt-4o-mini")
        .system("You answer in one short sentence.")
        .user("What is the capital of Japan?")
        .send()
        .await;

    match resp {
        Ok(r) => println!("answer: {:?}", r.choices),
        Err(e) => eprintln!("(expected in offline mode) {e}"),
    }
    Ok(())
}
