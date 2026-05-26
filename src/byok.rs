//! BYOK (Bring-Your-Own-Key) helpers.
//!
//! BYOK lets a customer plug their own vendor API key (OpenAI, Anthropic,
//! Gemini, ...) into the infrai routing layer so they bypass our markup and
//! key-pool routing for that vendor only. This module supplies the **client
//! side primitives** — the server still owns trust and rotation.

use serde::{Deserialize, Serialize};

/// Vendor-namespaced BYOK provider. Mirrors `infrai-spec/enums/byok_provider.yaml`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ByokProvider {
    Openai,
    Anthropic,
    Gemini,
    Cohere,
    Mistral,
    Bedrock,
    AzureOpenai,
    Resend,
    Sendgrid,
    Postmark,
    Twilio,
    Plivo,
    Stripe,
    Paddle,
    R2,
    S3,
    Gcs,
    Recaptcha,
    Hcaptcha,
    Turnstile,
}

/// A BYOK credential blob attached to outgoing requests via the
/// `X-Infrai-Byok` header.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ByokCredential {
    pub provider: ByokProvider,
    /// Opaque vendor key (e.g. `sk-...`). **Never logged.**
    pub key: String,
    /// Optional per-vendor region override.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Optional per-vendor project/org id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
}

impl ByokCredential {
    /// Construct a minimal BYOK credential.
    pub fn new(provider: ByokProvider, key: impl Into<String>) -> Self {
        Self { provider, key: key.into(), region: None, project: None }
    }

    /// Render as a single header value: `provider=openai;key=sk-...;region=us-east-1`.
    ///
    /// We use a key-value form (not JSON) so it survives logging redaction
    /// uniformly across reverse proxies.
    pub fn to_header_value(&self) -> String {
        let mut s = format!("provider={};key={}", provider_str(&self.provider), self.key);
        if let Some(r) = &self.region {
            s.push_str(&format!(";region={}", r));
        }
        if let Some(p) = &self.project {
            s.push_str(&format!(";project={}", p));
        }
        s
    }
}

/// Wire-form serialization of the provider enum (snake_case matches the spec).
fn provider_str(p: &ByokProvider) -> &'static str {
    use ByokProvider::*;
    match p {
        Openai => "openai",
        Anthropic => "anthropic",
        Gemini => "gemini",
        Cohere => "cohere",
        Mistral => "mistral",
        Bedrock => "bedrock",
        AzureOpenai => "azure_openai",
        Resend => "resend",
        Sendgrid => "sendgrid",
        Postmark => "postmark",
        Twilio => "twilio",
        Plivo => "plivo",
        Stripe => "stripe",
        Paddle => "paddle",
        R2 => "r2",
        S3 => "s3",
        Gcs => "gcs",
        Recaptcha => "recaptcha",
        Hcaptcha => "hcaptcha",
        Turnstile => "turnstile",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_basic() {
        let c = ByokCredential::new(ByokProvider::Openai, "sk-abc");
        assert_eq!(c.to_header_value(), "provider=openai;key=sk-abc");
    }

    #[test]
    fn header_with_region_project() {
        let mut c = ByokCredential::new(ByokProvider::AzureOpenai, "x");
        c.region = Some("us".into());
        c.project = Some("proj_1".into());
        assert_eq!(
            c.to_header_value(),
            "provider=azure_openai;key=x;region=us;project=proj_1"
        );
    }
}
