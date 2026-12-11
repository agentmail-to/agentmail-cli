pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Pause or resume a polling webhook. Fields left out are left as they are.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebhooksUpdatePollingWebhookRequest {
    /// Set to false to pause the subscription: its token stops working at once, and the events that arrive
    /// while it is disabled are kept. While it is disabled, a create with its `client_id` returns `409`.
    /// Set to true to resume it, then create again with the same `client_id` to get a new token, which reads
    /// the kept events from where your consumer left off. Re-enabling requires the read permission for every
    /// restricted event type the subscription receives: `label_spam_read`, `label_blocked_read`, or
    /// `label_unauthenticated_read` for the received variants, `message_read` for `message.security.*`, and
    /// `calendar_event_read` for `calendar.event.*`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

impl WebhooksUpdatePollingWebhookRequest {
    pub fn builder() -> WebhooksUpdatePollingWebhookRequestBuilder {
        <WebhooksUpdatePollingWebhookRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebhooksUpdatePollingWebhookRequestBuilder {
    enabled: Option<bool>,
}

impl WebhooksUpdatePollingWebhookRequestBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebhooksUpdatePollingWebhookRequest`].
    pub fn build(self) -> Result<WebhooksUpdatePollingWebhookRequest, BuildError> {
        Ok(WebhooksUpdatePollingWebhookRequest {
            enabled: self.enabled,
        })
    }
}
