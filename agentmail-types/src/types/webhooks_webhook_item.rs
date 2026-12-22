pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebhooksWebhookItem {
    #[serde(default)]
    pub webhook_id: WebhooksWebhookId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<WebhooksWebhookDescription>,
    #[serde(default)]
    pub url: WebhooksUrl,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_types: Option<EventTypes>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pod_ids: Option<PodIds>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbox_ids: Option<InboxIds>,
    /// ID of the pod the webhook belongs to: the pod it was created in, or the pod of the inbox it
    /// belongs to. Absent for an organization webhook and on some inbox webhooks. This is not the
    /// list of pods it receives events for; see `pod_ids`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pod_id: Option<String>,
    /// ID of the inbox the webhook belongs to, if it was created for an inbox. This is not the list
    /// of inboxes it receives events for; see `inbox_ids`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbox_id: Option<String>,
    /// Whether the webhook is enabled. It becomes false when you disable it, and also when deliveries to
    /// the URL have failed for 5 days, in which case AgentMail sends no notification. Re-enable it with
    /// update and `enabled` set to true.
    #[serde(default)]
    pub enabled: bool,
    /// Time at which webhook was last updated.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub updated_at: DateTime<FixedOffset>,
    /// Time at which webhook was created.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<WebhooksClientId>,
}

impl WebhooksWebhookItem {
    pub fn builder() -> WebhooksWebhookItemBuilder {
        <WebhooksWebhookItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebhooksWebhookItemBuilder {
    webhook_id: Option<WebhooksWebhookId>,
    description: Option<WebhooksWebhookDescription>,
    url: Option<WebhooksUrl>,
    event_types: Option<EventTypes>,
    pod_ids: Option<PodIds>,
    inbox_ids: Option<InboxIds>,
    pod_id: Option<String>,
    inbox_id: Option<String>,
    enabled: Option<bool>,
    updated_at: Option<DateTime<FixedOffset>>,
    created_at: Option<DateTime<FixedOffset>>,
    client_id: Option<WebhooksClientId>,
}

impl WebhooksWebhookItemBuilder {
    pub fn webhook_id(mut self, value: WebhooksWebhookId) -> Self {
        self.webhook_id = Some(value);
        self
    }

    pub fn description(mut self, value: WebhooksWebhookDescription) -> Self {
        self.description = Some(value);
        self
    }

    pub fn url(mut self, value: WebhooksUrl) -> Self {
        self.url = Some(value);
        self
    }

    pub fn event_types(mut self, value: EventTypes) -> Self {
        self.event_types = Some(value);
        self
    }

    pub fn pod_ids(mut self, value: PodIds) -> Self {
        self.pod_ids = Some(value);
        self
    }

    pub fn inbox_ids(mut self, value: InboxIds) -> Self {
        self.inbox_ids = Some(value);
        self
    }

    pub fn pod_id(mut self, value: impl Into<String>) -> Self {
        self.pod_id = Some(value.into());
        self
    }

    pub fn inbox_id(mut self, value: impl Into<String>) -> Self {
        self.inbox_id = Some(value.into());
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn client_id(mut self, value: WebhooksClientId) -> Self {
        self.client_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebhooksWebhookItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`webhook_id`](WebhooksWebhookItemBuilder::webhook_id)
    /// - [`url`](WebhooksWebhookItemBuilder::url)
    /// - [`enabled`](WebhooksWebhookItemBuilder::enabled)
    /// - [`updated_at`](WebhooksWebhookItemBuilder::updated_at)
    /// - [`created_at`](WebhooksWebhookItemBuilder::created_at)
    pub fn build(self) -> Result<WebhooksWebhookItem, BuildError> {
        Ok(WebhooksWebhookItem {
            webhook_id: self.webhook_id.ok_or_else(|| BuildError::missing_field("webhook_id"))?,
            description: self.description,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
            event_types: self.event_types,
            pod_ids: self.pod_ids,
            inbox_ids: self.inbox_ids,
            pod_id: self.pod_id,
            inbox_id: self.inbox_id,
            enabled: self.enabled.ok_or_else(|| BuildError::missing_field("enabled"))?,
            updated_at: self.updated_at.ok_or_else(|| BuildError::missing_field("updated_at"))?,
            created_at: self.created_at.ok_or_else(|| BuildError::missing_field("created_at"))?,
            client_id: self.client_id,
        })
    }
}
