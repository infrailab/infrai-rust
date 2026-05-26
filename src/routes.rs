//! routes.rs — canonical capability -> {method, path} table.
//!
//! GENERATED from infrai-spec/gateway/routes.json (the cross-language SSOT
//! every Infrai client imports). DO NOT hand-edit paths in module files;
//! resolve them via [`resolve`]. The guard test tests/routes_test.rs asserts
//! this table stays aligned with infrai-spec/gateway/routes.json.

/// One canonical capability binding.
#[derive(Debug, Clone, Copy)]
pub struct Route {
    pub method: &'static str,
    pub path: &'static str,
    pub idempotent: bool,
    pub module: &'static str,
    pub path_params: &'static [&'static str],
}

/// The full canonical route table, indexed by capability key.
pub static ROUTES: &[(&str, Route)] = &[
    ("account.activate", Route { method: "POST", path: "/v1/activate", idempotent: true, module: "account-billing", path_params: &[] }),
    ("account.whoami", Route { method: "GET", path: "/v1/account", idempotent: false, module: "account-billing", path_params: &[] }),
    ("account.balance", Route { method: "GET", path: "/v1/account/balance", idempotent: false, module: "account-billing", path_params: &[] }),
    ("account.topup", Route { method: "POST", path: "/v1/account/topup", idempotent: true, module: "account-billing", path_params: &[] }),
    ("account.keys.list", Route { method: "GET", path: "/v1/account/keys", idempotent: false, module: "account-billing", path_params: &[] }),
    ("account.keys.create", Route { method: "POST", path: "/v1/account/keys", idempotent: true, module: "account-billing", path_params: &[] }),
    ("account.keys.revoke", Route { method: "DELETE", path: "/v1/account/keys/{id}", idempotent: true, module: "account-billing", path_params: &["id"] }),
    ("account.tier", Route { method: "GET", path: "/v1/account/tier", idempotent: false, module: "account-billing", path_params: &[] }),
    ("account.tier.upgrade", Route { method: "POST", path: "/v1/account/tier/upgrade", idempotent: true, module: "account-billing", path_params: &[] }),
    ("account.usage", Route { method: "GET", path: "/v1/account/usage", idempotent: false, module: "account-billing", path_params: &[] }),
    ("ai.chat", Route { method: "POST", path: "/v1/ai/chat", idempotent: true, module: "ai-runtime", path_params: &[] }),
    ("ai.embed", Route { method: "POST", path: "/v1/ai/embed", idempotent: true, module: "ai-runtime", path_params: &[] }),
    ("ai.image", Route { method: "POST", path: "/v1/ai/image", idempotent: true, module: "ai-runtime", path_params: &[] }),
    ("ai.vision", Route { method: "POST", path: "/v1/ai/vision", idempotent: true, module: "ai-runtime", path_params: &[] }),
    ("ai.tts", Route { method: "POST", path: "/v1/ai/tts", idempotent: true, module: "ai-runtime", path_params: &[] }),
    ("ai.asr", Route { method: "POST", path: "/v1/ai/asr", idempotent: true, module: "ai-runtime", path_params: &[] }),
    ("ai.realtime.token", Route { method: "POST", path: "/v1/ai/realtime/token", idempotent: true, module: "ai-runtime", path_params: &[] }),
    ("email.send", Route { method: "POST", path: "/v1/email/send", idempotent: true, module: "comm-email", path_params: &[] }),
    ("email.get", Route { method: "GET", path: "/v1/email/{id}", idempotent: false, module: "comm-email", path_params: &["id"] }),
    ("email.list", Route { method: "GET", path: "/v1/email", idempotent: false, module: "comm-email", path_params: &[] }),
    ("email.update", Route { method: "PATCH", path: "/v1/email/{id}", idempotent: true, module: "comm-email", path_params: &["id"] }),
    ("email.cancel", Route { method: "POST", path: "/v1/email/{id}/cancel", idempotent: true, module: "comm-email", path_params: &["id"] }),
    ("email.suppress", Route { method: "POST", path: "/v1/email/suppress", idempotent: true, module: "comm-email", path_params: &[] }),
    ("email.domain.verify", Route { method: "POST", path: "/v1/email/domains/verify", idempotent: true, module: "comm-email", path_params: &[] }),
    ("sms.send", Route { method: "POST", path: "/v1/sms/send", idempotent: true, module: "sms", path_params: &[] }),
    ("sms.otp", Route { method: "POST", path: "/v1/sms/otp", idempotent: true, module: "sms", path_params: &[] }),
    ("sms.verify", Route { method: "POST", path: "/v1/sms/verify", idempotent: true, module: "sms", path_params: &[] }),
    ("sms.status", Route { method: "GET", path: "/v1/sms/{id}", idempotent: false, module: "sms", path_params: &["id"] }),
    ("sms.list", Route { method: "GET", path: "/v1/sms", idempotent: false, module: "sms", path_params: &[] }),
    ("scheduling.cron.create", Route { method: "POST", path: "/v1/scheduling/cron", idempotent: true, module: "scheduling", path_params: &[] }),
    ("scheduling.cron.get", Route { method: "GET", path: "/v1/scheduling/cron/{id}", idempotent: false, module: "scheduling", path_params: &["id"] }),
    ("scheduling.cron.list", Route { method: "GET", path: "/v1/scheduling/cron", idempotent: false, module: "scheduling", path_params: &[] }),
    ("scheduling.cron.delete", Route { method: "DELETE", path: "/v1/scheduling/cron/{id}", idempotent: true, module: "scheduling", path_params: &["id"] }),
    ("scheduling.run.list", Route { method: "GET", path: "/v1/scheduling/runs", idempotent: false, module: "scheduling", path_params: &[] }),
    ("scheduling.queue.publish", Route { method: "POST", path: "/v1/scheduling/queue/publish", idempotent: true, module: "scheduling", path_params: &[] }),
    ("scheduling.queue.consume", Route { method: "POST", path: "/v1/scheduling/queue/consume", idempotent: false, module: "scheduling", path_params: &[] }),
    ("scheduling.webhook.send", Route { method: "POST", path: "/v1/scheduling/webhook/send", idempotent: true, module: "scheduling", path_params: &[] }),
    ("scheduling.webhook.subscribe", Route { method: "POST", path: "/v1/scheduling/webhook/subscribe", idempotent: true, module: "scheduling", path_params: &[] }),
    ("scheduling.webhook.delivery", Route { method: "GET", path: "/v1/scheduling/webhook/deliveries/{id}", idempotent: false, module: "scheduling", path_params: &["id"] }),
    ("observability.error.capture", Route { method: "POST", path: "/v1/observability/errors", idempotent: true, module: "observability", path_params: &[] }),
    ("observability.error.groups", Route { method: "GET", path: "/v1/observability/errors/groups", idempotent: false, module: "observability", path_params: &[] }),
    ("observability.event.track", Route { method: "POST", path: "/v1/observability/events", idempotent: true, module: "observability", path_params: &[] }),
    ("observability.span.report", Route { method: "POST", path: "/v1/observability/spans", idempotent: true, module: "observability", path_params: &[] }),
    ("observability.metric.report", Route { method: "POST", path: "/v1/observability/metrics", idempotent: true, module: "observability", path_params: &[] }),
    ("observability.flag.is_enabled", Route { method: "GET", path: "/v1/observability/flags/{key}", idempotent: false, module: "observability", path_params: &["key"] }),
    ("observability.flag.set", Route { method: "POST", path: "/v1/observability/flags", idempotent: true, module: "observability", path_params: &[] }),
    ("public_url.create", Route { method: "POST", path: "/v1/public-url", idempotent: true, module: "public-url", path_params: &[] }),
    ("public_url.get", Route { method: "GET", path: "/v1/public-url/{id}", idempotent: false, module: "public-url", path_params: &["id"] }),
    ("public_url.claim", Route { method: "POST", path: "/v1/public-url/{id}/claim", idempotent: true, module: "public-url", path_params: &["id"] }),
    ("public_url.delete", Route { method: "DELETE", path: "/v1/public-url/{id}", idempotent: true, module: "public-url", path_params: &["id"] }),
    ("public_url.domain.create", Route { method: "POST", path: "/v1/public-url/domains", idempotent: true, module: "public-url", path_params: &[] }),
    ("captcha.verify", Route { method: "POST", path: "/v1/captcha/verify", idempotent: true, module: "captcha", path_params: &[] }),
    ("captcha.widget.create", Route { method: "POST", path: "/v1/captcha/widgets", idempotent: true, module: "captcha", path_params: &[] }),
    ("pdf.generate", Route { method: "POST", path: "/v1/pdf/generate", idempotent: true, module: "pdf", path_params: &[] }),
    ("pdf.merge", Route { method: "POST", path: "/v1/pdf/merge", idempotent: true, module: "pdf", path_params: &[] }),
    ("pdf.split", Route { method: "POST", path: "/v1/pdf/split", idempotent: true, module: "pdf", path_params: &[] }),
    ("pdf.ocr", Route { method: "POST", path: "/v1/pdf/ocr", idempotent: true, module: "pdf", path_params: &[] }),
    ("pdf.watermark", Route { method: "POST", path: "/v1/pdf/watermark", idempotent: true, module: "pdf", path_params: &[] }),
    ("image.process", Route { method: "POST", path: "/v1/image/process", idempotent: true, module: "image-process", path_params: &[] }),
    ("image.metadata", Route { method: "POST", path: "/v1/image/metadata", idempotent: true, module: "image-process", path_params: &[] }),
    ("realtime.token.issue", Route { method: "POST", path: "/v1/realtime/token", idempotent: true, module: "realtime", path_params: &[] }),
    ("realtime.channel.create", Route { method: "POST", path: "/v1/realtime/channels", idempotent: true, module: "realtime", path_params: &[] }),
    ("realtime.channel.delete", Route { method: "DELETE", path: "/v1/realtime/channels/{channel}", idempotent: true, module: "realtime", path_params: &["channel"] }),
    ("realtime.publish", Route { method: "POST", path: "/v1/realtime/publish", idempotent: true, module: "realtime", path_params: &[] }),
    ("realtime.presence.get", Route { method: "GET", path: "/v1/realtime/channels/{channel}/presence", idempotent: false, module: "realtime", path_params: &["channel"] }),
    ("storage.bucket.create", Route { method: "POST", path: "/v1/storage/buckets", idempotent: true, module: "storage", path_params: &[] }),
    ("storage.bucket.list", Route { method: "GET", path: "/v1/storage/buckets", idempotent: false, module: "storage", path_params: &[] }),
    ("storage.object.presign", Route { method: "POST", path: "/v1/storage/buckets/{bucket}/objects/{key}/presign", idempotent: true, module: "storage", path_params: &["bucket", "key"] }),
    ("storage.object.delete", Route { method: "DELETE", path: "/v1/storage/buckets/{bucket}/objects/{key}", idempotent: true, module: "storage", path_params: &["bucket", "key"] }),
    ("analytics.track", Route { method: "POST", path: "/v1/analytics/track", idempotent: true, module: "analytics", path_params: &[] }),
    ("analytics.identify", Route { method: "POST", path: "/v1/analytics/identify", idempotent: true, module: "analytics", path_params: &[] }),
    ("analytics.funnel", Route { method: "POST", path: "/v1/analytics/funnel", idempotent: false, module: "analytics", path_params: &[] }),
    ("analytics.cohort", Route { method: "POST", path: "/v1/analytics/cohort", idempotent: false, module: "analytics", path_params: &[] }),
    ("video.generate", Route { method: "POST", path: "/v1/video/generate", idempotent: true, module: "ai-video", path_params: &[] }),
    ("video.status", Route { method: "GET", path: "/v1/video/jobs/{id}", idempotent: false, module: "ai-video", path_params: &["id"] }),
    ("video.cancel", Route { method: "POST", path: "/v1/video/jobs/{id}/cancel", idempotent: true, module: "ai-video", path_params: &["id"] }),
    ("billing.charge.create", Route { method: "POST", path: "/v1/billing/charges", idempotent: true, module: "billing", path_params: &[] }),
    ("billing.charge.get", Route { method: "GET", path: "/v1/billing/charges/{id}", idempotent: false, module: "billing", path_params: &["id"] }),
    ("billing.refund.create", Route { method: "POST", path: "/v1/billing/refunds", idempotent: true, module: "billing", path_params: &[] }),
    ("byok.register", Route { method: "POST", path: "/v1/byok", idempotent: true, module: "account-billing", path_params: &[] }),
    ("byok.list", Route { method: "GET", path: "/v1/byok", idempotent: false, module: "account-billing", path_params: &[] }),
    ("byok.test", Route { method: "POST", path: "/v1/byok/{id}/test", idempotent: true, module: "account-billing", path_params: &["id"] }),
    ("byok.disable", Route { method: "POST", path: "/v1/byok/{id}/disable", idempotent: true, module: "account-billing", path_params: &["id"] }),
    ("byok.revoke", Route { method: "DELETE", path: "/v1/byok/{id}", idempotent: true, module: "account-billing", path_params: &["id"] }),
];

/// Look up a capability's canonical [`Route`].
pub fn get(capability: &str) -> Option<Route> {
    ROUTES.iter().find(|(c, _)| *c == capability).map(|(_, r)| *r)
}

/// Resolve a capability to its canonical (method, path), substituting any
/// `{id}`-style path params (percent-encoded). Returns the static path when
/// there are no params. Panics on unknown capability / missing param — both
/// are programmer errors (the capability set is closed and SSOT-generated).
pub fn resolve(capability: &str, path_params: &[(&str, &str)]) -> (&'static str, String) {
    let r = get(capability).unwrap_or_else(|| panic!("routes: unknown capability {capability}"));
    let mut path = r.path.to_string();
    for p in r.path_params {
        let v = path_params
            .iter()
            .find(|(k, _)| k == p)
            .map(|(_, v)| *v)
            .unwrap_or_else(|| panic!("routes: capability {capability} requires path param {p}"));
        path = path.replace(&format!("{{{p}}}"), &urlencode(v));
    }
    (r.method, path)
}

/// Minimal percent-encoding for a single path segment value.
fn urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
