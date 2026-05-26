//! All module APIs.
//!
//! Each `*Module` is a thin façade over the `Client` that scopes calls to a
//! specific `infrai_module_id`. They are cheap to construct (no allocations).
//!
//! Modules exposed cover the GA-14 surface plus `analytics`, `account_billing`,
//! `ai_video`, `public_url`, `cron`, `flag`, `error_track`. All paths are
//! bound to the routes.json SSOT (see test_sdk_module_path_parity).
//!
//! `deploy`, `db`, `auth` archived 2026-05-24 (R9 — Phase 3 candidates);
//! sources preserved under archive/phase3-candidates/sdk/rust/.

pub mod ai_runtime;
pub mod email;
pub mod sms;
pub mod pdf;
pub mod image_process;
pub mod captcha;
pub mod realtime;
pub mod cron;
pub mod flag;
pub mod error_track;
// deploy / db / auth archived 2026-05-24 (R9 — Phase 3 candidates).
pub mod analytics;
pub mod account_billing;
pub mod ai_video;
pub mod public_url;

pub use ai_runtime::AiRuntimeModule;
pub use email::EmailModule;
pub use sms::SmsModule;
pub use pdf::PdfModule;
pub use image_process::ImageProcessModule;
pub use captcha::CaptchaModule;
pub use realtime::RealtimeModule;
pub use cron::CronModule;
pub use flag::FlagModule;
pub use error_track::ErrorTrackModule;
// DeployModule / DbModule / AuthModule archived 2026-05-24 (R9 — Phase 3 candidates).
pub use analytics::AnalyticsModule;
pub use account_billing::AccountBillingModule;
pub use ai_video::AiVideoModule;
pub use public_url::PublicUrlModule;
