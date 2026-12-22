pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebhooksRotateWebhookSecretOptions {
    /// How long the previous secret also signs deliveries, in seconds, from `0` to `604800` (7 days).
    /// Defaults to `86400` (24 hours).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grace_period_seconds: Option<i64>,
}

impl WebhooksRotateWebhookSecretOptions {
    pub fn builder() -> WebhooksRotateWebhookSecretOptionsBuilder {
        <WebhooksRotateWebhookSecretOptionsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebhooksRotateWebhookSecretOptionsBuilder {
    grace_period_seconds: Option<i64>,
}

impl WebhooksRotateWebhookSecretOptionsBuilder {
    pub fn grace_period_seconds(mut self, value: i64) -> Self {
        self.grace_period_seconds = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebhooksRotateWebhookSecretOptions`].
    pub fn build(self) -> Result<WebhooksRotateWebhookSecretOptions, BuildError> {
        Ok(WebhooksRotateWebhookSecretOptions {
            grace_period_seconds: self.grace_period_seconds,
        })
    }
}
