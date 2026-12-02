# Hypersender for Laravel Rust

Send WhatsApp messages, SMS and OTP codes from a [Laravel Rust](https://laravel.com/rust) app, and get Hypersender webhooks as Laravel events.

[Hypersender](https://hypersender.com) links your own WhatsApp number by QR code and sends SMS from your Android phone's SIM. Plans start at $9.99/month per number, with a 5-day free trial.

This is the Rust version of [hypersender/hypersender-laravel](https://github.com/hypersender/hypersender-laravel). The PHP docs are at [docs.hypersender.com](https://docs.hypersender.com/v2/packages-and-sdks/laravel/installation).

## Install

```shell
cargo add hypersender-laravel
```

Register the provider in `src/app.rs`:

```rust
use laravel::Application;

Application::configure()
    .with_providers(|providers| {
        providers.add(hypersender_laravel::HypersenderServiceProvider);
    })
```

Add your keys to `.env`. You'll find the instance ID and API token on the instance page in the Hypersender dashboard.

```ini
HYPERSENDER_WHATSAPP_API_KEY=
HYPERSENDER_WHATSAPP_INSTANCE_ID=

HYPERSENDER_SMS_API_KEY=
HYPERSENDER_SMS_INSTANCE_ID=

HYPERSENDER_OTP_API_KEY=
HYPERSENDER_OTP_INSTANCE_ID=
```

Set only the products you use.

## WhatsApp

Inject `Whatsapp` into a handler, listener, job or command:

```rust
use hypersender_laravel::Whatsapp;
use laravel::container::Inject;

pub async fn send(whatsapp: Inject<Whatsapp>) -> laravel::Result<String> {
    let response = whatsapp
        .send_text("201234567890@c.us", "Your order has shipped")
        .await?;

    Ok(response.text().into_owned())
}
```

Chat IDs are the phone number with country code and no `+`, followed by `@c.us`. Groups end in `@g.us`.

| Method | Endpoint |
| --- | --- |
| `send_text(chat, text)` | `/send-text` |
| `safe_send_text(chat, text)` | `/send-text-safe` (adds typing and delays) |
| `reply_text(chat, text, message_id)` | `/send-text` with `reply_to` |
| `send_image_url(chat, url, caption)`, `send_image_file(chat, file, caption)` | `/send-image` |
| `send_file_url(chat, url, file_name, caption)`, `send_file(chat, file, caption)` | `/send-file` |
| `send_video_url(chat, url, as_note, caption)`, `send_video_file(..)` | `/send-video` |
| `send_voice_url(chat, url)`, `send_voice_file(chat, file)` | `/send-voice` |
| `send_location(chat, lat, lng, title)` | `/send-location` |
| `send_poll(chat, poll)` | `/send-poll` |
| `forward_message`, `send_seen`, `start_typing`, `stop_typing` | |
| `react_to_message`, `delete_message`, `check_contact_exists`, `get_queued_request` | |
| `post(uri, json)`, `get(uri, query)` | Any other endpoint |

File methods take a Laravel `Attachment`:

```rust
use laravel::http::client::Attachment;

whatsapp
    .send_file("201234567890@c.us", Attachment::from_path("storage/app/invoice.pdf"), Some("Your invoice"))
    .await?;
```

Every method returns the HTTP client's `Response`. A non-2xx answer from Hypersender comes back as an error, so `?` stops on it.

## SMS

```rust
use hypersender_laravel::Sms;

pub async fn notify(sms: Inject<Sms>) -> laravel::Result<()> {
    sms.send_message("+201234567890", "Your order has shipped", "order-42").await?;

    Ok(())
}
```

The last argument is your own request ID, used to look the message up later. For scheduling, retries or expiry, pass the full body to `send`:

```rust
sms.send(json!({
    "to": "+201234567890",
    "content": "Your code is 4821",
    "request_id": "login-7",
    "message_expiration_seconds": 120,
}))
.await?;
```

## OTP

```rust
use hypersender_laravel::Otp;

// Send a 6-digit code that expires in 5 minutes.
otp.request_code("201234567890@c.us", 6, "Acme", 300).await?;

// Check the code the user typed.
let valid = otp.validate_code("201234567890@c.us", "482193").await?.successful();

// Or send a one-tap login link.
otp.generate_link(
    "201234567890@c.us",
    600,
    "Acme",
    json!({ "prompt": "Tap to log in", "success": "You're in", "failed": "Try again", "expired": "Link expired" }),
    json!({ "success": "https://acme.com/login/ok", "failed": "https://acme.com/login/failed" }),
)
.await?;
```

## Webhooks

The provider adds two routes to the `api` group, outside CSRF protection:

- `POST /api/whatsapp/webhook`
- `POST /api/sms/webhook`

Paste those URLs into the instance's webhook settings in the Hypersender dashboard. To change the paths, set `HYPERSENDER_WHATSAPP_WEBHOOK_ROUTE` or `HYPERSENDER_SMS_WEBHOOK_ROUTE`.

If you set an authorization secret in the dashboard, set the same value here, and requests without it get a `401`:

```ini
HYPERSENDER_WHATSAPP_WEBHOOK_AUTHORIZATION_SECRET=
HYPERSENDER_SMS_WEBHOOK_AUTHORIZATION_SECRET=
```

Each webhook becomes an event in `hypersender_laravel::events`, holding the full JSON body in `payload`:

| WhatsApp webhook | Event |
| --- | --- |
| `message.any` | `MessageAny` |
| `message.ack` | `MessageAck` |
| `message.revoked` | `MessageRevoked` |
| `message.waiting` | `MessageWaiting` |
| `message.reaction` | `MessageReaction` |
| `presence.update` | `PresenceUpdate` |
| `poll.vote`, `poll.vote.failed` | `PollVote`, `PollVoteFailed` |

SMS webhooks map the same way: `message.phone.delivered` is `MessagePhoneDelivered`, `phone.heartbeat.offline` is `PhoneHeartbeatOffline`, and so on.

Listen for them like any Laravel event. This one replies to every incoming WhatsApp message:

```rust
use hypersender_laravel::Whatsapp;
use hypersender_laravel::events::MessageAny;
use laravel::container::Inject;
use laravel::event::{Event, listener};

#[listener]
pub async fn auto_reply(event: Event<MessageAny>, whatsapp: Inject<Whatsapp>) -> laravel::Result<()> {
    let message = &event.payload["data"]["payload"];

    // message.any also fires for messages you send, so skip those.
    if message["fromMe"] == true {
        return Ok(());
    }

    whatsapp.send_text(message["from"].as_str().unwrap_or_default(), "Thanks, we got your message").await?;

    Ok(())
}
```

The webhook answers Hypersender right away and runs your listeners in the background. Background events aren't retried, so for work that must finish, use `#[listener(queued)]`. Every event derives `Queueable`.

## Testing your app

Fake the HTTP client so your tests never hit Hypersender:

```rust
use laravel::http::client;

let http = client::fake().with("app.hypersender.com/*", json!({ "id": "msg-1" }));

app.post("/orders/1/ship").await.assert_ok();

http.assert_sent(|request| request.url().ends_with("/send-text"));
```

And fake events to test your webhook handling:

```rust
use hypersender_laravel::events::MessageAny;
use laravel::event;

let events = event::fake();

app.post("/api/whatsapp/webhook")
    .json(json!({ "event": "message.any", "data": { "payload": { "body": "hi" } } }))
    .await
    .assert_ok();

events.assert_dispatched::<MessageAny>();
```

## Configuration

| Variable | Default |
| --- | --- |
| `HYPERSENDER_WHATSAPP_BASE_URL` | `https://app.hypersender.com/api/whatsapp/v2` |
| `HYPERSENDER_SMS_BASE_URL` | `https://app.hypersender.com/api/sms/v1` |
| `HYPERSENDER_OTP_BASE_URL` | `https://app.hypersender.com/api/otp/v2` |
| `HYPERSENDER_WHATSAPP_WEBHOOK_ROUTE` | `/whatsapp/webhook` (under `/api`) |
| `HYPERSENDER_SMS_WEBHOOK_ROUTE` | `/sms/webhook` (under `/api`) |

You can also change values in code with `config.section_mut::<HypersenderConfig>()` inside `with_config`.

## Development

```shell
cargo test
```

## License

MIT
