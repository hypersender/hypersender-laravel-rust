//! Webhook events. Each holds the full webhook `payload` as JSON.
//!
//! ```ignore
//! #[listener]
//! pub async fn on_message(event: Event<hypersender_laravel_rust::events::MessageAny>) {
//!     tracing::info!(payload = %event.payload, "WhatsApp message");
//! }
//! ```

use laravel::event::Event;
use laravel::queue::Queueable;
use serde_json::Value;

macro_rules! events {
    ($dispatch:ident { $($name:ident = $event:literal),* $(,)? }) => {
        $(
            #[doc = concat!("The `", $event, "` webhook.")]
            #[derive(Debug, Clone, Event, Queueable)]
            pub struct $name {
                pub payload: Value,
            }
        )*

        /// Dispatch the event named in the payload in the background. `false` for an unknown name.
        pub(crate) fn $dispatch(name: &str, payload: Value) -> laravel::Result<bool> {
            match name {
                $($event => $name { payload }.dispatch_background().map(|_| true),)*
                _ => Ok(false),
            }
        }
    };
}

events!(dispatch_whatsapp {
    MessageAny = "message.any",
    MessageAck = "message.ack",
    MessageRevoked = "message.revoked",
    MessageWaiting = "message.waiting",
    MessageReaction = "message.reaction",
    PresenceUpdate = "presence.update",
    PollVote = "poll.vote",
    PollVoteFailed = "poll.vote.failed",
});

events!(dispatch_sms {
    PhoneHeartbeatReceived = "phone.heartbeat.received",
    PhoneHeartbeatOnline = "phone.heartbeat.online",
    PhoneHeartbeatOffline = "phone.heartbeat.offline",
    PhoneHeartbeatMissed = "phone.heartbeat.missed",
    PhoneHeartbeatDisabled = "phone.heartbeat.disabled",
    MessageSendFailed = "message.send.failed",
    MessagePhoneDelivered = "message.phone.delivered",
    MessagePhoneReceived = "message.phone.received",
    MessageNotificationScheduled = "message.notification.scheduled",
    MessagePhoneSent = "message.phone.sent",
    MessageSendExpired = "message.send.expired",
    MessageNotificationFailed = "message.notification.failed",
    MessagePhoneUssd = "message.phone.ussd",
    PhoneLogout = "phone.logout",
    MessageCallMissed = "message.call.missed",
});
