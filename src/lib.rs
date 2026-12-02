//! Hypersender for Laravel Rust: send WhatsApp and SMS messages, OTP codes, and receive
//! webhooks as Laravel events.
//!
//! ```ignore
//! Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(hypersender_laravel_rust::HypersenderServiceProvider);
//!     })
//! ```

mod clients;
pub mod events;
mod webhooks;

use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

pub use clients::{Otp, Sms, Whatsapp};
pub use webhooks::{sms_webhook, whatsapp_webhook};

/// Hypersender settings, read from the environment.
#[derive(Debug, Clone, Section)]
pub struct HypersenderConfig {
    #[env("HYPERSENDER_WHATSAPP_API_KEY")]
    pub whatsapp_api_key: Option<String>,
    #[env("HYPERSENDER_WHATSAPP_INSTANCE_ID")]
    pub whatsapp_instance_id: Option<String>,
    #[env("HYPERSENDER_WHATSAPP_WEBHOOK_AUTHORIZATION_SECRET")]
    pub whatsapp_webhook_secret: Option<String>,
    #[env("HYPERSENDER_WHATSAPP_WEBHOOK_ROUTE", default = "/whatsapp/webhook")]
    pub whatsapp_webhook_route: String,
    #[env(
        "HYPERSENDER_WHATSAPP_BASE_URL",
        default = "https://app.hypersender.com/api/whatsapp/v2"
    )]
    pub whatsapp_base_url: String,

    #[env("HYPERSENDER_SMS_API_KEY")]
    pub sms_api_key: Option<String>,
    #[env("HYPERSENDER_SMS_INSTANCE_ID")]
    pub sms_instance_id: Option<String>,
    #[env("HYPERSENDER_SMS_WEBHOOK_AUTHORIZATION_SECRET")]
    pub sms_webhook_secret: Option<String>,
    #[env("HYPERSENDER_SMS_WEBHOOK_ROUTE", default = "/sms/webhook")]
    pub sms_webhook_route: String,
    #[env(
        "HYPERSENDER_SMS_BASE_URL",
        default = "https://app.hypersender.com/api/sms/v1"
    )]
    pub sms_base_url: String,

    #[env("HYPERSENDER_OTP_API_KEY")]
    pub otp_api_key: Option<String>,
    #[env("HYPERSENDER_OTP_INSTANCE_ID")]
    pub otp_instance_id: Option<String>,
    #[env(
        "HYPERSENDER_OTP_BASE_URL",
        default = "https://app.hypersender.com/api/otp/v2"
    )]
    pub otp_base_url: String,
}

/// Registers the config section, the `Whatsapp`, `Sms` and `Otp` services, and the webhook
/// routes (in the `api` group, so `/api/whatsapp/webhook` and `/api/sms/webhook` by default).
pub struct HypersenderServiceProvider;

impl ServiceProvider for HypersenderServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(async |app| {
            Whatsapp::from_config(app.config().section::<HypersenderConfig>())
        });
        app.singleton(async |app| Sms::from_config(app.config().section::<HypersenderConfig>()));
        app.singleton(async |app| Otp::from_config(app.config().section::<HypersenderConfig>()));

        let config = app.config().section::<HypersenderConfig>().clone();
        app.routing().api(move |route| {
            route.post(&config.whatsapp_webhook_route, whatsapp_webhook);
            route.post(&config.sms_webhook_route, sms_webhook);
        });
    }
}
