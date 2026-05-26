//! Example: attach a BYOK credential so AI runtime requests bypass our key pool.

use infrai::byok::{ByokCredential, ByokProvider};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let openai_key = std::env::var("OPENAI_API_KEY").unwrap_or_else(|_| "sk-demo".into());

    let cred = ByokCredential::new(ByokProvider::Openai, openai_key);
    let client = infrai::Client::builder()
        .api_key("sk_infrai")
        .default_byok(cred.clone())
        .build()?;

    println!("client built; byok header would be: {}", cred.to_header_value());
    let _ = client; // suppress unused warning
    Ok(())
}
