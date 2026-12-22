pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebhooksWebhook {
    #[serde(flatten)]
    pub webhooks_webhook_item_fields: WebhooksWebhookItem,
    /// Secret for webhook signature verification.
    #[serde(default)]
    pub secret: String,
}

impl WebhooksWebhook {
    pub fn builder() -> WebhooksWebhookBuilder {
        <WebhooksWebhookBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebhooksWebhookBuilder {
    webhooks_webhook_item_fields: Option<WebhooksWebhookItem>,
    secret: Option<String>,
}

impl WebhooksWebhookBuilder {
    pub fn webhooks_webhook_item_fields(mut self, value: WebhooksWebhookItem) -> Self {
        self.webhooks_webhook_item_fields = Some(value);
        self
    }

    pub fn secret(mut self, value: impl Into<String>) -> Self {
        self.secret = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebhooksWebhook`].
    /// This method will fail if any of the following fields are not set:
    /// - [`webhooks_webhook_item_fields`](WebhooksWebhookBuilder::webhooks_webhook_item_fields)
    /// - [`secret`](WebhooksWebhookBuilder::secret)
    pub fn build(self) -> Result<WebhooksWebhook, BuildError> {
        Ok(WebhooksWebhook {
            webhooks_webhook_item_fields: self.webhooks_webhook_item_fields.ok_or_else(|| BuildError::missing_field("webhooks_webhook_item_fields"))?,
            secret: self.secret.ok_or_else(|| BuildError::missing_field("secret"))?,
        })
    }
}
