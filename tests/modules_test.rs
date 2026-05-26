//! One smoke test per module — just verifies the façade is reachable + clonable.
//!
//! No network is involved; these never hit the server.

use infrai::Client;

fn c() -> Client {
    Client::builder().api_key("sk_test").build().unwrap()
}

#[test] fn ai_runtime_accessor()    { let _ = c().ai_runtime(); }
#[test] fn email_accessor()         { let _ = c().email(); }
#[test] fn sms_accessor()           { let _ = c().sms(); }
#[test] fn pdf_accessor()           { let _ = c().pdf(); }
#[test] fn image_process_accessor() { let _ = c().image_process(); }
#[test] fn captcha_accessor()       { let _ = c().captcha(); }
#[test] fn realtime_accessor()      { let _ = c().realtime(); }
#[test] fn cron_accessor()          { let _ = c().cron(); }
#[test] fn flag_accessor()          { let _ = c().flag(); }
#[test] fn error_track_accessor()   { let _ = c().error_track(); }
// deploy / db / auth accessors archived 2026-05-24 (R9 — Phase 3 candidates).
#[test] fn analytics_accessor()     { let _ = c().analytics(); }

#[test]
fn chat_builder_requires_model() {
    let cli = c();
    let m = cli.ai_runtime();
    let b = m.chat().user("hi");
    let body = b.build_body();
    assert_eq!(body["model"], "");
}

#[test]
fn chat_builder_canonical_body() {
    let cli = c();
    let m = cli.ai_runtime();
    let b = m.chat().model("gpt-4o-mini").user("hello").temperature(0.7);
    let body = b.build_body();
    assert_eq!(body["model"], "gpt-4o-mini");
    assert_eq!(body["messages"][0]["role"], "user");
    assert_eq!(body["messages"][0]["content"], "hello");
    assert_eq!(body["temperature"], 0.7);
}

#[test]
fn chat_builder_multi_turn() {
    let cli = c();
    let m = cli.ai_runtime();
    let body = m
        .chat()
        .model("x")
        .system("be terse")
        .user("hi")
        .assistant("hello")
        .user("again")
        .build_body();
    assert_eq!(body["messages"].as_array().unwrap().len(), 4);
}
