//! `Client` — the main entry point.
//!
//! `Client` is `Clone + Send + Sync` and holds **no mutable internal state**;
//! cloning is cheap (it wraps `Arc<HttpTransport>`).

use crate::byok::ByokCredential;
use crate::errors::InfraiError;
use crate::modules::*;
use crate::transport::{HttpTransport, RetryPolicy};
use std::sync::Arc;
use std::time::Duration;

/// Immutable configuration for [`Client`].
#[derive(Debug, Clone)]
pub struct ClientConfig {
    pub base_url: String,
    pub api_key: String,
    pub timeout: Duration,
    pub retry: RetryPolicy,
    pub default_byok: Option<ByokCredential>,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            base_url: "https://api.infrai.com".into(),
            api_key: String::new(),
            timeout: Duration::from_secs(30),
            retry: RetryPolicy::default(),
            default_byok: None,
        }
    }
}

/// Builder for [`Client`].
#[derive(Debug, Clone, Default)]
pub struct ClientBuilder {
    cfg: ClientConfig,
}

impl ClientBuilder {
    pub fn api_key(mut self, k: impl Into<String>) -> Self {
        self.cfg.api_key = k.into();
        self
    }

    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.cfg.base_url = url.into();
        self
    }

    pub fn timeout(mut self, d: Duration) -> Self {
        self.cfg.timeout = d;
        self
    }

    pub fn retry(mut self, r: RetryPolicy) -> Self {
        self.cfg.retry = r;
        self
    }

    pub fn default_byok(mut self, c: ByokCredential) -> Self {
        self.cfg.default_byok = Some(c);
        self
    }

    pub fn build(self) -> Result<Client, InfraiError> {
        if self.cfg.api_key.is_empty() {
            return Err(InfraiError::Config("api_key required".into()));
        }
        let transport = HttpTransport::new(
            self.cfg.base_url.clone(),
            self.cfg.api_key.clone(),
            self.cfg.timeout,
            self.cfg.retry,
        )?;
        Ok(Client {
            inner: Arc::new(Inner {
                cfg: self.cfg,
                transport,
            }),
        })
    }
}

pub(crate) struct Inner {
    pub cfg: ClientConfig,
    pub transport: HttpTransport,
}

#[derive(Clone)]
pub struct Client {
    pub(crate) inner: Arc<Inner>,
}

impl Client {
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    pub fn config(&self) -> &ClientConfig {
        &self.inner.cfg
    }

    // --- 18 module accessors ----------------------------------------------------

    pub fn ai_runtime(&self) -> AiRuntimeModule { AiRuntimeModule::new(self.clone()) }
    pub fn email(&self) -> EmailModule { EmailModule::new(self.clone()) }
    pub fn sms(&self) -> SmsModule { SmsModule::new(self.clone()) }
    pub fn pdf(&self) -> PdfModule { PdfModule::new(self.clone()) }
    pub fn image_process(&self) -> ImageProcessModule { ImageProcessModule::new(self.clone()) }
    pub fn captcha(&self) -> CaptchaModule { CaptchaModule::new(self.clone()) }
    pub fn realtime(&self) -> RealtimeModule { RealtimeModule::new(self.clone()) }
    pub fn cron(&self) -> CronModule { CronModule::new(self.clone()) }
    pub fn flag(&self) -> FlagModule { FlagModule::new(self.clone()) }
    pub fn error_track(&self) -> ErrorTrackModule { ErrorTrackModule::new(self.clone()) }
    // deploy / db / auth accessors archived 2026-05-24 (R9 — Phase 3 candidates).
    pub fn analytics(&self) -> AnalyticsModule { AnalyticsModule::new(self.clone()) }
    // R6 trio: account_billing / ai_video / public_url
    pub fn account_billing(&self) -> AccountBillingModule { AccountBillingModule::new(self.clone()) }
    pub fn ai_video(&self) -> AiVideoModule { AiVideoModule::new(self.clone()) }
    pub fn public_url(&self) -> PublicUrlModule { PublicUrlModule::new(self.clone()) }

    // --- LIVE-FIRST §13.5 discovery ---------------------------------------------
    //
    // These mirror the offline/shape path (`infrai::discovery::*`) but GET the
    // edge's PUBLIC discovery meta-endpoints first, falling back to the embedded
    // static manifest (labelled `source == StaticFallback`) when the edge is
    // unreachable. They reuse this client's reqwest instance + base URL and send
    // the Bearer key only when one is configured (the surface is PUBLIC). A live
    // `404` is an honest "unknown capability" and surfaces as
    // `InfraiError::InvalidInput` (with suggestions) — it does NOT fall back.

    /// Build the reqwest-backed discovery fetcher from this client's transport.
    fn discovery_fetcher(&self) -> crate::discovery::live::ReqwestFetcher {
        let t = &self.inner.transport;
        crate::discovery::live::ReqwestFetcher {
            client: t.inner.clone(),
            base_url: t.base_url.clone(),
            api_key: t.api_key.clone(),
            user_agent: t.user_agent.clone(),
        }
    }

    /// LIVE-first params JSON Schema for a capability (e.g. `ai.chat`). The
    /// returned schema's `vendor` enum reflects the CURRENT active vendors when
    /// the edge answered; falls back to the embedded static shape (which has no
    /// live vendor enum) when unreachable. Carries a [`source`] marker + a `note`
    /// on fallback. A live `404` → `Err(InfraiError::InvalidInput)`.
    ///
    /// [`source`]: crate::discovery::live::DiscoverySource
    pub async fn discover_params(
        &self,
        id: &str,
    ) -> Result<crate::discovery::live::LiveParams, InfraiError> {
        crate::discovery::live::fetch_params(&self.discovery_fetcher(), id).await
    }

    /// LIVE-first structured signature/help for a capability. Live wins for the
    /// dynamic facts (current vendors / availability / params vendor enum); the
    /// stable fields (examples / errors / summary) are backfilled from the static
    /// manifest when the live detail omits them.
    pub async fn discover_help(
        &self,
        id: &str,
    ) -> Result<crate::discovery::live::LiveHelp, InfraiError> {
        crate::discovery::live::fetch_help(&self.discovery_fetcher(), id).await
    }

    /// LIVE-first capabilities grouped by module (the `infrai modules list`
    /// surface). Live rows carry the current availability/vendors; `availability`
    /// is merged from the stable shape (the live index omits it). Falls back to
    /// the embedded static rollup when the edge is unreachable (no `Err` — this
    /// listing always answers).
    pub async fn discover_modules(&self) -> crate::discovery::live::LiveModules {
        crate::discovery::live::fetch_modules(&self.discovery_fetcher()).await
    }
}

impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Client")
            .field("base_url", &self.inner.cfg.base_url)
            .field("timeout", &self.inner.cfg.timeout)
            // api_key intentionally redacted
            .finish()
    }
}
