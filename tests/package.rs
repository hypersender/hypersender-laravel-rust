use hypersender_laravel_rust::events::{MessageAck, MessageAny, MessagePhoneDelivered};
use hypersender_laravel_rust::{HypersenderServiceProvider, Otp, Sms, Whatsapp};
use laravel::event;
use laravel::foundation::ApplicationBuilder;
use laravel::http::Method;
use laravel::http::client::{self, Attachment};
use laravel::testing::prelude::*;
use serde_json::json;

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("HYPERSENDER_WHATSAPP_API_KEY", "wa-key"),
            ("HYPERSENDER_WHATSAPP_INSTANCE_ID", "wa-instance"),
            ("HYPERSENDER_SMS_API_KEY", "sms-key"),
            ("HYPERSENDER_SMS_INSTANCE_ID", "sms-instance"),
            ("HYPERSENDER_OTP_API_KEY", "otp-key"),
            ("HYPERSENDER_OTP_INSTANCE_ID", "otp-instance"),
        ])
        .with_providers(|providers| {
            providers.add(HypersenderServiceProvider);
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn sends_whatsapp_text() -> laravel::Result<()> {
    let http = client::fake().with("app.hypersender.com/*", json!({ "id": "msg-1" }));

    let whatsapp = laravel::resolve::<Whatsapp>().await?;
    let response = whatsapp
        .send_text("201234567890@c.us", "Hello from Laravel Rust")
        .await?;

    assert_eq!(response.json::<serde_json::Value>()?["id"], "msg-1");
    http.assert_sent(|request| {
        request.method() == Method::POST
            && request.url() == "https://app.hypersender.com/api/whatsapp/v2/wa-instance/send-text"
            && request.has_header("authorization", "Bearer wa-key")
            && request.data()
                == json!({ "chatId": "201234567890@c.us", "text": "Hello from Laravel Rust" })
    });
    Ok(())
}

#[laravel::test(app = create)]
async fn sends_whatsapp_media() -> laravel::Result<()> {
    let http = client::fake();
    let whatsapp = laravel::resolve::<Whatsapp>().await?;

    whatsapp
        .send_image_url("201234567890@c.us", "https://example.com/a.png", Some("Hi"))
        .await?;
    whatsapp
        .send_file(
            "201234567890@c.us",
            Attachment::from_data("pdf bytes", "invoice.pdf"),
            None,
        )
        .await?;

    http.assert_sent(|request| {
        request.url().ends_with("/send-image")
            && request.data() == json!({ "chatId": "201234567890@c.us", "url": "https://example.com/a.png", "caption": "Hi" })
    });
    http.assert_sent(|request| {
        request.url().ends_with("/send-file")
            && request.has_file("file", "invoice.pdf")
            && request.data()["chatId"] == "201234567890@c.us"
    });
    Ok(())
}

#[laravel::test(app = create)]
async fn api_errors_are_returned() -> laravel::Result<()> {
    let _http = client::fake().with("*", 401);

    let result = laravel::resolve::<Whatsapp>()
        .await?
        .send_text("1@c.us", "hi")
        .await;

    assert!(result.is_err());
    Ok(())
}

fn create_without_credentials() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(HypersenderServiceProvider);
        })
        .create()
}

#[laravel::test(app = create_without_credentials)]
async fn missing_instance_id_fails() {
    let error = laravel::resolve::<Whatsapp>()
        .await
        .err()
        .expect("should fail")
        .to_string();

    assert!(error.contains("instance ID is missing"), "{error}");
}

#[laravel::test(app = create)]
async fn sends_sms() -> laravel::Result<()> {
    let http = client::fake();

    laravel::resolve::<Sms>()
        .await?
        .send_message("+201234567890", "Your order shipped", "order-42")
        .await?;

    http.assert_sent(|request| {
        request.url() == "https://app.hypersender.com/api/sms/v1/sms-instance/send-message"
            && request.has_header("authorization", "Bearer sms-key")
            && request.data() == json!({ "to": "+201234567890", "content": "Your order shipped", "request_id": "order-42" })
    });
    Ok(())
}

#[laravel::test(app = create)]
async fn otp_request_validate_and_link() -> laravel::Result<()> {
    let http = client::fake();
    let otp = laravel::resolve::<Otp>().await?;

    otp.request_code("201234567890@c.us", 6, "Acme", 300)
        .await?;
    otp.validate_code("201234567890@c.us", "123456").await?;
    otp.generate_link(
        "201234567890@c.us",
        600,
        "Acme",
        json!({ "prompt": "Tap to log in", "success": "Done", "failed": "Failed", "expired": "Expired" }),
        json!({ "success": "https://acme.test/ok", "failed": "https://acme.test/fail" }),
    )
    .await?;

    http.assert_sent(|request| {
        request.url() == "https://app.hypersender.com/api/otp/v2/otp-instance/request-code"
            && request.data()["length"] == 6
            && request.data()["expires"] == 300
    });
    http.assert_sent(|request| {
        request.url().ends_with("/validate-code") && request.data()["code"] == "123456"
    });
    http.assert_sent(|request| {
        request.url().ends_with("/generate-link")
            && request.data()["callback"]["success"] == "https://acme.test/ok"
    });
    Ok(())
}

#[laravel::test(app = create)]
async fn whatsapp_webhook_dispatches_events(app: Application) {
    let events = event::fake();

    app.post("/api/whatsapp/webhook")
        .json(json!({ "event": "message.any", "data": { "payload": { "from": "201234567890@c.us", "fromMe": false, "body": "hi" } } }))
        .await
        .assert_ok();
    app.post("/api/whatsapp/webhook")
        .json(json!({ "event": "message.ack" }))
        .await
        .assert_ok();

    events.assert_dispatched_where::<MessageAny>(|event| {
        event.payload["data"]["payload"]["body"] == "hi"
    });
    events.assert_dispatched::<MessageAck>();
}

#[laravel::test(app = create)]
async fn sms_webhook_dispatches_events(app: Application) {
    let events = event::fake();

    app.post("/api/sms/webhook")
        .json(json!({ "event": "message.phone.delivered" }))
        .await
        .assert_ok();

    events.assert_dispatched::<MessagePhoneDelivered>();
}

#[laravel::test(app = create)]
async fn unknown_webhook_events_are_rejected(app: Application) {
    let events = event::fake();

    app.post("/api/whatsapp/webhook")
        .json(json!({ "event": "nope" }))
        .await
        .assert_status(422);

    events.assert_nothing_dispatched();
}

fn create_with_secret() -> Application {
    configure()
        .with_envs([(
            "HYPERSENDER_WHATSAPP_WEBHOOK_AUTHORIZATION_SECRET",
            "s3cret",
        )])
        .create()
}

#[laravel::test(app = create_with_secret)]
async fn webhook_secret_is_checked(app: Application) {
    let events = event::fake();

    app.post("/api/whatsapp/webhook")
        .json(json!({ "event": "message.any" }))
        .await
        .assert_status(401);
    app.post("/api/whatsapp/webhook")
        .header("authorization", "s3cret")
        .json(json!({ "event": "message.any" }))
        .await
        .assert_ok();

    events.assert_dispatched_times::<MessageAny>(1);
}

fn create_with_route() -> Application {
    configure()
        .with_envs([("HYPERSENDER_WHATSAPP_WEBHOOK_ROUTE", "/hooks/wa")])
        .create()
}

#[laravel::test(app = create_with_route)]
async fn webhook_route_is_configurable(app: Application) {
    let _events = event::fake();

    app.post("/api/hooks/wa")
        .json(json!({ "event": "message.waiting" }))
        .await
        .assert_ok();
}
