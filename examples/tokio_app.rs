//! Example: a small concurrent tokio app that fans out 4 requests across
//! 4 modules and joins them.
//!
//! ```bash
//! INFRAI_API_KEY=sk_live_xxx cargo run --example tokio_app
//! ```

use serde_json::json;
use tokio::task;

#[tokio::main(flavor = "multi_thread", worker_threads = 4)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("INFRAI_API_KEY").unwrap_or_else(|_| "sk_test".into());
    let client = infrai::Client::builder().api_key(api_key).build()?;

    let c1 = client.clone();
    let c2 = client.clone();
    let c3 = client.clone();
    let c4 = client.clone();

    let t1 = task::spawn(async move {
        c1.ai_runtime().chat().model("gpt-4o-mini").user("ping").send().await
    });
    let t2 = task::spawn(async move {
        c2.email().send(json!({"to":"a@b.com","subject":"hi","html":"<p>hi</p>"})).await
    });
    let t3 = task::spawn(async move {
        c3.cron().list().await
    });
    let t4 = task::spawn(async move {
        c4.flag().create(json!({"key":"new_ui","enabled":true})).await
    });

    let (r1, r2, r3, r4) = tokio::join!(t1, t2, t3, t4);
    println!("ai_runtime: {:?}", r1.unwrap().is_err());
    println!("email     : {:?}", r2.unwrap().is_err());
    println!("cron      : {:?}", r3.unwrap().is_err());
    println!("flag      : {:?}", r4.unwrap().is_err());
    Ok(())
}
