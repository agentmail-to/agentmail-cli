pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// An audit log event was stored. Sent to organization and pod webhooks, never to inbox
/// webhooks or WebSockets, and only to a webhook whose `event_types` names it. Subscribing
/// requires the `audit_log_read` permission. Delivery is at least once and in no set order:
/// deduplicate on `event_id` and order changes by `audit_log.occurred_at`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AuditLogCreatedEvent {
    pub r#type: AuditLogCreatedEventType,
    pub event_type: AuditLogCreatedEventEventType,
    /// Equals `audit_log.event_id`.
    #[serde(default)]
    pub event_id: EventId,
    #[serde(default)]
    pub audit_log: AuditLog,
}

impl AuditLogCreatedEvent {
    pub fn builder() -> AuditLogCreatedEventBuilder {
        <AuditLogCreatedEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuditLogCreatedEventBuilder {
    r#type: Option<AuditLogCreatedEventType>,
    event_type: Option<AuditLogCreatedEventEventType>,
    event_id: Option<EventId>,
    audit_log: Option<AuditLog>,
}

impl AuditLogCreatedEventBuilder {
    pub fn r#type(mut self, value: AuditLogCreatedEventType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn event_type(mut self, value: AuditLogCreatedEventEventType) -> Self {
        self.event_type = Some(value);
        self
    }

    pub fn event_id(mut self, value: EventId) -> Self {
        self.event_id = Some(value);
        self
    }

    pub fn audit_log(mut self, value: AuditLog) -> Self {
        self.audit_log = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AuditLogCreatedEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](AuditLogCreatedEventBuilder::r#type)
    /// - [`event_type`](AuditLogCreatedEventBuilder::event_type)
    /// - [`event_id`](AuditLogCreatedEventBuilder::event_id)
    /// - [`audit_log`](AuditLogCreatedEventBuilder::audit_log)
    pub fn build(self) -> Result<AuditLogCreatedEvent, BuildError> {
        Ok(AuditLogCreatedEvent {
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
            event_type: self.event_type.ok_or_else(|| BuildError::missing_field("event_type"))?,
            event_id: self.event_id.ok_or_else(|| BuildError::missing_field("event_id"))?,
            audit_log: self.audit_log.ok_or_else(|| BuildError::missing_field("audit_log"))?,
        })
    }
}
