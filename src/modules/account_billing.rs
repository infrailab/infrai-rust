//! `account_billing` module — account / wallet / topup / tier.
//!
//! Mirrors the canonical surface defined in
//! `infrai-sdk-packages/typescript/src/modules/account-billing.ts` and
//! `infrai-sdk-packages/python/src/infrai/modules/account_billing.py`.
//!
//! Wire-level module id is the canonical `account-billing` (kebab-case),
//! which is what server-side error envelopes will echo back in
//! `error.module`. We keep the Rust file name snake_case per the rest of the
//! crate.

use crate::client::Client;
use crate::errors::InfraiError;
use crate::transport::{Method, RequestSpec};
use serde_json::Value;

const MODULE: &str = "account-billing";

/// Account / wallet / topup / tier module.
pub struct AccountBillingModule {
    client: Client,
}

impl AccountBillingModule {
    /// Build a new module façade. Not normally called directly — use
    /// [`crate::Client::account_billing`].
    pub fn new(client: Client) -> Self { Self { client } }

    /// Fetch the account summary (kind / status / tier / balance).
    ///
    /// `GET /v1/account`
    pub async fn get(&self) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Get, "/v1/account", MODULE);
        self.client.inner.transport.execute(req).await
    }

    /// Current wallet balance.
    ///
    /// `GET /v1/account/balance`
    pub async fn balance(&self) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Get, "/v1/account/balance", MODULE);
        self.client.inner.transport.execute(req).await
    }

    /// Synchronous top-up. `body` is the canonical
    /// `{amount_usd, payment_method_id?, return_url?, idempotency_key?}` shape.
    ///
    /// `POST /v1/account/topup`
    pub async fn topup(&self, body: Value) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, "/v1/account/topup", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }

    /// Upgrade the account's tier.
    ///
    /// `POST /v1/account/tier/upgrade`
    pub async fn tier_upgrade(&self, target_tier: &str) -> Result<Value, InfraiError> {
        let body = serde_json::json!({ "target_tier": target_tier });
        let req = RequestSpec::new(Method::Post, "/v1/account/tier/upgrade", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }
}
