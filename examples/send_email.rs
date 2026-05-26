//! Example: send a transactional email.

use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("INFRAI_API_KEY").unwrap_or_else(|_| "sk_test".into());
    let client = infrai::Client::builder().api_key(api_key).build()?;

    let body = json!({
        "from": "no-reply@example.com",
        "to": ["alice@example.com"],
        "subject": "hi from infrai-rust",
        "html": "<p>hello</p>",
    });

    match client.email().send(body).await {
        Ok(r) => println!("sent: {r}"),
        Err(e) => eprintln!("(offline) {e}"),
    }
    Ok(())
}
