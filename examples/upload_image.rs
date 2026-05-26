//! Example: upload an image and apply a watermark via `image_process.process`.

use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("INFRAI_API_KEY").unwrap_or_else(|_| "sk_test".into());
    let client = infrai::Client::builder().api_key(api_key).build()?;

    let body = json!({
        "source": {"url": "https://example.com/photo.png"},
        "pipeline": [
            {"op": "watermark", "text": "© infrai", "position": "bottom-right"},
            {"op": "resize", "width": 1024}
        ],
        "format": "webp",
    });

    match client.image_process().process(body).await {
        Ok(r) => println!("processed: {r}"),
        Err(e) => eprintln!("(offline) {e}"),
    }
    Ok(())
}
