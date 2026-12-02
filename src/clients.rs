use laravel::http::client::{self, Attachment, PendingRequest, Response};
use serde_json::{Value, json};

use crate::HypersenderConfig;

type Result = std::result::Result<Response, client::Error>;

/// A request template with the instance's base URL, bearer token and JSON headers.
fn api(
    base_url: &str,
    token: Option<&str>,
    instance_id: Option<&str>,
    name: &str,
) -> laravel::Result<PendingRequest> {
    let instance_id = instance_id.filter(|id| !id.is_empty()).ok_or_else(|| {
        laravel::abort_with(
            500,
            format!(
                "Hypersender {name} instance ID is missing. Set HYPERSENDER_{}_INSTANCE_ID.",
                name.to_uppercase()
            ),
        )
    })?;

    Ok(
        client::base_url(format!("{}/{instance_id}", base_url.trim_end_matches('/')))
            .token(token.unwrap_or_default())
            .user_agent("Hypersender Laravel Rust SDK")
            .accept_json()
            .ensure_successful(),
    )
}

/// Drops `null` fields so optional arguments left as `None` aren't sent.
fn compact(mut body: Value) -> Value {
    if let Value::Object(map) = &mut body {
        map.retain(|_, value| !value.is_null());
    }
    body
}

/// Multipart text fields from a JSON object, skipping `null`s.
fn fields(body: Value) -> Vec<(String, String)> {
    let Value::Object(map) = compact(body) else {
        return vec![];
    };
    map.into_iter()
        .map(|(key, value)| {
            (
                key,
                value
                    .as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| value.to_string()),
            )
        })
        .collect()
}

/// The WhatsApp API. Inject it with `Inject<Whatsapp>`.
///
/// Chat IDs look like `201234567890@c.us` for people and `...@g.us` for groups.
#[derive(Clone)]
pub struct Whatsapp {
    api: PendingRequest,
}

impl Whatsapp {
    pub fn new(base_url: &str, api_key: &str, instance_id: &str) -> laravel::Result<Self> {
        Ok(Self {
            api: api(base_url, Some(api_key), Some(instance_id), "whatsapp")?,
        })
    }

    pub fn from_config(config: &HypersenderConfig) -> laravel::Result<Self> {
        Ok(Self {
            api: api(
                &config.whatsapp_base_url,
                config.whatsapp_api_key.as_deref(),
                config.whatsapp_instance_id.as_deref(),
                "whatsapp",
            )?,
        })
    }

    /// POST any endpoint not covered below, e.g. `post("/send-contact-card", json!({..}))`.
    pub async fn post(&self, uri: &str, body: Value) -> Result {
        self.api.post(uri).json(compact(body)).await
    }

    pub async fn get(&self, uri: &str, query: Value) -> Result {
        self.api.get(uri).query(compact(query)).await
    }

    async fn upload(&self, uri: &str, file: Attachment, body: Value) -> Result {
        self.api
            .post(uri)
            .attach("file", file)
            .form(fields(body))
            .await
    }

    pub async fn send_text(&self, chat_id: &str, text: &str) -> Result {
        self.post("/send-text", json!({ "chatId": chat_id, "text": text }))
            .await
    }

    /// Like `send_text`, but Hypersender adds typing and delays to look human.
    pub async fn safe_send_text(&self, chat_id: &str, text: &str) -> Result {
        self.post(
            "/send-text-safe",
            json!({ "chatId": chat_id, "text": text }),
        )
        .await
    }

    pub async fn reply_text(&self, chat_id: &str, text: &str, reply_to: &str) -> Result {
        self.post(
            "/send-text",
            json!({ "chatId": chat_id, "text": text, "reply_to": reply_to }),
        )
        .await
    }

    pub async fn send_image_url(&self, chat_id: &str, url: &str, caption: Option<&str>) -> Result {
        self.post(
            "/send-image",
            json!({ "chatId": chat_id, "url": url, "caption": caption }),
        )
        .await
    }

    pub async fn send_image_file(
        &self,
        chat_id: &str,
        file: Attachment,
        caption: Option<&str>,
    ) -> Result {
        self.upload(
            "/send-image",
            file,
            json!({ "chatId": chat_id, "caption": caption }),
        )
        .await
    }

    pub async fn send_file_url(
        &self,
        chat_id: &str,
        url: &str,
        file_name: Option<&str>,
        caption: Option<&str>,
    ) -> Result {
        self.post(
            "/send-file",
            json!({ "chatId": chat_id, "url": url, "filename": file_name, "caption": caption }),
        )
        .await
    }

    pub async fn send_file(
        &self,
        chat_id: &str,
        file: Attachment,
        caption: Option<&str>,
    ) -> Result {
        self.upload(
            "/send-file",
            file,
            json!({ "chatId": chat_id, "caption": caption }),
        )
        .await
    }

    pub async fn send_video_url(
        &self,
        chat_id: &str,
        url: &str,
        as_note: bool,
        caption: Option<&str>,
    ) -> Result {
        self.post(
            "/send-video",
            json!({ "chatId": chat_id, "url": url, "asNote": as_note, "caption": caption }),
        )
        .await
    }

    pub async fn send_video_file(
        &self,
        chat_id: &str,
        file: Attachment,
        as_note: bool,
        caption: Option<&str>,
    ) -> Result {
        self.upload(
            "/send-video",
            file,
            json!({ "chatId": chat_id, "asNote": as_note, "caption": caption }),
        )
        .await
    }

    pub async fn send_voice_url(&self, chat_id: &str, url: &str) -> Result {
        self.post("/send-voice", json!({ "chatId": chat_id, "url": url }))
            .await
    }

    pub async fn send_voice_file(&self, chat_id: &str, file: Attachment) -> Result {
        self.upload("/send-voice", file, json!({ "chatId": chat_id }))
            .await
    }

    pub async fn send_location(
        &self,
        chat_id: &str,
        latitude: f64,
        longitude: f64,
        title: &str,
    ) -> Result {
        self.post(
            "/send-location",
            json!({ "chatId": chat_id, "latitude": latitude, "longitude": longitude, "title": title }),
        )
        .await
    }

    /// `poll` is `{ "name": "..", "options": [..], "multipleAnswers": false }`.
    pub async fn send_poll(&self, chat_id: &str, poll: Value) -> Result {
        self.post("/send-poll", json!({ "chatId": chat_id, "poll": poll }))
            .await
    }

    pub async fn forward_message(&self, chat_id: &str, message_id: &str) -> Result {
        self.post(
            "/forward-message",
            json!({ "chatId": chat_id, "messageId": message_id }),
        )
        .await
    }

    pub async fn send_seen(&self, chat_id: &str, message_id: &str) -> Result {
        self.post(
            "/send-seen",
            json!({ "chatId": chat_id, "messageId": message_id }),
        )
        .await
    }

    pub async fn start_typing(&self, chat_id: &str) -> Result {
        self.post("/start-typing", json!({ "chatId": chat_id }))
            .await
    }

    pub async fn stop_typing(&self, chat_id: &str) -> Result {
        self.post("/stop-typing", json!({ "chatId": chat_id }))
            .await
    }

    pub async fn react_to_message(&self, message_id: &str, reaction: &str) -> Result {
        self.api
            .put("/react-to-message")
            .json(json!({ "messageId": message_id, "reaction": reaction }))
            .await
    }

    pub async fn delete_message(&self, chat_id: &str, message_id: &str) -> Result {
        self.api
            .delete("/delete-message")
            .query([("chatId", chat_id), ("messageId", message_id)])
            .await
    }

    pub async fn check_contact_exists(&self, phone: &str) -> Result {
        self.post("/contacts/check-exists", json!({ "phone": phone }))
            .await
    }

    pub async fn get_queued_request(&self, uuid: &str) -> Result {
        self.api
            .get("/queued-requests/{uuid}")
            .url_parameters([("uuid", uuid)])
            .await
    }
}

/// The SMS API (messages sent from your Android phone's SIM). Inject it with `Inject<Sms>`.
#[derive(Clone)]
pub struct Sms {
    api: PendingRequest,
}

impl Sms {
    pub fn new(base_url: &str, api_key: &str, instance_id: &str) -> laravel::Result<Self> {
        Ok(Self {
            api: api(base_url, Some(api_key), Some(instance_id), "sms")?,
        })
    }

    pub fn from_config(config: &HypersenderConfig) -> laravel::Result<Self> {
        Ok(Self {
            api: api(
                &config.sms_base_url,
                config.sms_api_key.as_deref(),
                config.sms_instance_id.as_deref(),
                "sms",
            )?,
        })
    }

    /// `to` is an E.164 number such as `+201234567890`. `request_id` is your own ID (a UUID works)
    /// to find the message later.
    pub async fn send_message(&self, to: &str, content: &str, request_id: &str) -> Result {
        self.send(json!({ "to": to, "content": content, "request_id": request_id }))
            .await
    }

    /// Send with every option the API takes: `schedule_send_at`, `max_send_attempts`,
    /// `message_expiration_seconds`.
    pub async fn send(&self, body: Value) -> Result {
        self.api.post("/send-message").json(compact(body)).await
    }

    pub async fn messages(&self, query: Value) -> Result {
        self.api.get("/messages").query(compact(query)).await
    }

    pub async fn delete_message(&self, message_id: &str) -> Result {
        self.api
            .delete("/delete-message")
            .query([("message_id", message_id)])
            .await
    }
}

/// The OTP API. Inject it with `Inject<Otp>`.
#[derive(Clone)]
pub struct Otp {
    api: PendingRequest,
}

impl Otp {
    pub fn new(base_url: &str, api_key: &str, instance_id: &str) -> laravel::Result<Self> {
        Ok(Self {
            api: api(base_url, Some(api_key), Some(instance_id), "otp")?,
        })
    }

    pub fn from_config(config: &HypersenderConfig) -> laravel::Result<Self> {
        Ok(Self {
            api: api(
                &config.otp_base_url,
                config.otp_api_key.as_deref(),
                config.otp_instance_id.as_deref(),
                "otp",
            )?,
        })
    }

    /// Send a code. `name` is your app's name in the message; `expires` is in seconds (60-1800).
    pub async fn request_code(
        &self,
        chat_id: &str,
        length: u8,
        name: &str,
        expires: u32,
    ) -> Result {
        self.api
            .post("/request-code")
            .json(json!({
                "chatId": chat_id,
                "length": length,
                "useNumber": true,
                "useLetter": false,
                "allCapital": false,
                "name": name,
                "expires": expires,
            }))
            .await
    }

    /// Request a code with every option: `useNumber`, `useLetter`, `allCapital`.
    pub async fn request_code_with(&self, body: Value) -> Result {
        self.api.post("/request-code").json(compact(body)).await
    }

    pub async fn validate_code(&self, chat_id: &str, code: &str) -> Result {
        self.api
            .post("/validate-code")
            .json(json!({ "chatId": chat_id, "code": code }))
            .await
    }

    /// `message` has `prompt`, `success`, `failed`, `expired`; `callback` has `success`, `failed`.
    pub async fn generate_link(
        &self,
        chat_id: &str,
        expires: u32,
        name: &str,
        message: Value,
        callback: Value,
    ) -> Result {
        self.api
            .post("/generate-link")
            .json(json!({
                "chatId": chat_id,
                "expires": expires,
                "name": name,
                "message": message,
                "callback": callback,
            }))
            .await
    }
}
