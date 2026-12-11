pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A change made in the organization: a resource was created, updated, or deleted, or a
/// stored credential was used. Requests that were refused or changed nothing are not recorded,
/// and neither are reads. Events are kept for 90 days.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AuditLog {
    #[serde(default)]
    pub event_id: AuditLogEventId,
    /// When the request that made the change arrived, or when a `system` action ran. Sort by
    /// this to order changes to the same resource.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub occurred_at: DateTime<FixedOffset>,
    /// What happened, as `<resource>.<verb>`, such as `inbox.created`, `api_key.updated`, or
    /// `domain.deleted`. A resource is `created`, `updated`, or `deleted`; a suspension, a
    /// rotation, or turning something on or off is `updated`, and `changes` says what changed.
    /// Using a stored credential has a verb of its own: `credential.retrieved`,
    /// `credential.signed`, `credential.asserted`, or `credential.proxied`. New actions are
    /// added over time, so handle one you don't recognize. See
    /// [Audit Log](/audit-log#actions) for the current list.
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub actor: AuditLogActor,
    #[serde(default)]
    pub organization_id: OrganizationId,
    /// ID of the pod the change was made in. Absent for a change made outside any pod, such as
    /// one to the organization itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pod_id: Option<String>,
    /// Resources the change applied to. Always at least one.
    #[serde(default)]
    pub targets: Vec<AuditLogTarget>,
    /// What the change set. Present on most updates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changes: Option<AuditLogChanges>,
    /// The API request that made the change. Absent when no request made it, such as a
    /// suspension by `moderation`, and for changes by AgentMail (`agentmail` and
    /// `agentmail-support`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<AuditLogRequest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<AuditLogError>,
}

impl AuditLog {
    pub fn builder() -> AuditLogBuilder {
        <AuditLogBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuditLogBuilder {
    event_id: Option<AuditLogEventId>,
    occurred_at: Option<DateTime<FixedOffset>>,
    action: Option<String>,
    actor: Option<AuditLogActor>,
    organization_id: Option<OrganizationId>,
    pod_id: Option<String>,
    targets: Option<Vec<AuditLogTarget>>,
    changes: Option<AuditLogChanges>,
    request: Option<AuditLogRequest>,
    error: Option<AuditLogError>,
}

impl AuditLogBuilder {
    pub fn event_id(mut self, value: AuditLogEventId) -> Self {
        self.event_id = Some(value);
        self
    }

    pub fn occurred_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.occurred_at = Some(value);
        self
    }

    pub fn action(mut self, value: impl Into<String>) -> Self {
        self.action = Some(value.into());
        self
    }

    pub fn actor(mut self, value: AuditLogActor) -> Self {
        self.actor = Some(value);
        self
    }

    pub fn organization_id(mut self, value: OrganizationId) -> Self {
        self.organization_id = Some(value);
        self
    }

    pub fn pod_id(mut self, value: impl Into<String>) -> Self {
        self.pod_id = Some(value.into());
        self
    }

    pub fn targets(mut self, value: Vec<AuditLogTarget>) -> Self {
        self.targets = Some(value);
        self
    }

    pub fn changes(mut self, value: AuditLogChanges) -> Self {
        self.changes = Some(value);
        self
    }

    pub fn request(mut self, value: AuditLogRequest) -> Self {
        self.request = Some(value);
        self
    }

    pub fn error(mut self, value: AuditLogError) -> Self {
        self.error = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AuditLog`].
    /// This method will fail if any of the following fields are not set:
    /// - [`event_id`](AuditLogBuilder::event_id)
    /// - [`occurred_at`](AuditLogBuilder::occurred_at)
    /// - [`action`](AuditLogBuilder::action)
    /// - [`actor`](AuditLogBuilder::actor)
    /// - [`organization_id`](AuditLogBuilder::organization_id)
    /// - [`targets`](AuditLogBuilder::targets)
    pub fn build(self) -> Result<AuditLog, BuildError> {
        Ok(AuditLog {
            event_id: self.event_id.ok_or_else(|| BuildError::missing_field("event_id"))?,
            occurred_at: self.occurred_at.ok_or_else(|| BuildError::missing_field("occurred_at"))?,
            action: self.action.ok_or_else(|| BuildError::missing_field("action"))?,
            actor: self.actor.ok_or_else(|| BuildError::missing_field("actor"))?,
            organization_id: self.organization_id.ok_or_else(|| BuildError::missing_field("organization_id"))?,
            pod_id: self.pod_id,
            targets: self.targets.ok_or_else(|| BuildError::missing_field("targets"))?,
            changes: self.changes,
            request: self.request,
            error: self.error,
        })
    }
}
