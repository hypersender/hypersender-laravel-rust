use laravel::config::Section;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::HypersenderConfig;
use crate::events::{dispatch_sms, dispatch_whatsapp};

/// `POST /api/whatsapp/webhook`: checks the secret, then dispatches the matching event.
pub async fn whatsapp_webhook(
    config: Section<HypersenderConfig>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    handle(
        config.whatsapp_webhook_secret.as_deref(),
        &request,
        dispatch_whatsapp,
    )
}

/// `POST /api/sms/webhook`: checks the secret, then dispatches the matching event.
pub async fn sms_webhook(
    config: Section<HypersenderConfig>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    handle(config.sms_webhook_secret.as_deref(), &request, dispatch_sms)
}

fn handle(
    secret: Option<&str>,
    request: &Request,
    dispatch: fn(&str, Value) -> laravel::Result<bool>,
) -> laravel::Result<Json<Value>> {
    if let Some(secret) = secret.filter(|secret| !secret.is_empty())
        && !constant_time_eq(
            secret.as_bytes(),
            request
                .header("authorization")
                .unwrap_or_default()
                .as_bytes(),
        )
    {
        return Err(laravel::abort_with(
            401,
            "Unauthorized Hypersender webhook request.",
        ));
    }

    let payload: Value = request.json()?;
    let name = payload["event"].as_str().unwrap_or_default().to_owned();

    if !dispatch(&name, payload)? {
        return Err(laravel::abort_with(
            422,
            format!("Unknown Hypersender webhook event `{name}`."),
        ));
    }

    Ok(Json(json!({ "status": "ok" })))
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |acc, (x, y)| acc | (x ^ y)) == 0
}
