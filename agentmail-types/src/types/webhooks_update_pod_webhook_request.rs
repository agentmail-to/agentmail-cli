pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Update a pod-scoped webhook. You can adjust which inboxes within the pod it listens to, replace
/// its `event_types`, change its `url` and `description`, and set `enabled`, but not change the pod
/// scope itself.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebhooksUpdatePodWebhookRequest {
    #[serde(flatten)]
    pub webhooks_update_inbox_webhook_request_fields: WebhooksUpdateInboxWebhookRequest,
    /// Inbox IDs to subscribe to the webhook. This only adds to what the webhook receives: on a webhook
    /// that covers its whole pod, it changes nothing. To receive only specific inboxes, create a webhook
    /// with `inbox_ids` instead. The webhook can list at most 10 inboxes and pods combined after the
    /// update.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub add_inbox_ids: Option<InboxIds>,
    /// Inbox IDs to unsubscribe from the webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove_inbox_ids: Option<InboxIds>,
}

impl WebhooksUpdatePodWebhookRequest {
    pub fn builder() -> WebhooksUpdatePodWebhookRequestBuilder {
        <WebhooksUpdatePodWebhookRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebhooksUpdatePodWebhookRequestBuilder {
    webhooks_update_inbox_webhook_request_fields: Option<WebhooksUpdateInboxWebhookRequest>,
    add_inbox_ids: Option<InboxIds>,
    remove_inbox_ids: Option<InboxIds>,
}

impl WebhooksUpdatePodWebhookRequestBuilder {
    pub fn webhooks_update_inbox_webhook_request_fields(mut self, value: WebhooksUpdateInboxWebhookRequest) -> Self {
        self.webhooks_update_inbox_webhook_request_fields = Some(value);
        self
    }

    pub fn add_inbox_ids(mut self, value: InboxIds) -> Self {
        self.add_inbox_ids = Some(value);
        self
    }

    pub fn remove_inbox_ids(mut self, value: InboxIds) -> Self {
        self.remove_inbox_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebhooksUpdatePodWebhookRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`webhooks_update_inbox_webhook_request_fields`](WebhooksUpdatePodWebhookRequestBuilder::webhooks_update_inbox_webhook_request_fields)
    pub fn build(self) -> Result<WebhooksUpdatePodWebhookRequest, BuildError> {
        Ok(WebhooksUpdatePodWebhookRequest {
            webhooks_update_inbox_webhook_request_fields: self.webhooks_update_inbox_webhook_request_fields.ok_or_else(|| BuildError::missing_field("webhooks_update_inbox_webhook_request_fields"))?,
            add_inbox_ids: self.add_inbox_ids,
            remove_inbox_ids: self.remove_inbox_ids,
        })
    }
}
