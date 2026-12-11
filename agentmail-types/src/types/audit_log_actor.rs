pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Who made the change.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AuditLogActor {
    /// Kind of actor. One of `api_key`, `user`, or `system`. `system` is anyone who is not a
    /// user or an API key of the organization: AgentMail's own services and staff, or a
    /// partner that manages the organization. More values may be added, so handle one you
    /// don't recognize.
    #[serde(default)]
    pub r#type: String,
    /// Which actor. The `api_key_id` for `api_key`, the user's ID for `user`. For `system`,
    /// `agentmail` (an AgentMail service), `agentmail-support` (AgentMail support staff),
    /// `moderation` (AgentMail's automated moderation), or the partner that manages the
    /// organization, such as `vercel`.
    #[serde(default)]
    pub id: String,
}

impl AuditLogActor {
    pub fn builder() -> AuditLogActorBuilder {
        <AuditLogActorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuditLogActorBuilder {
    r#type: Option<String>,
    id: Option<String>,
}

impl AuditLogActorBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AuditLogActor`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](AuditLogActorBuilder::r#type)
    /// - [`id`](AuditLogActorBuilder::id)
    pub fn build(self) -> Result<AuditLogActor, BuildError> {
        Ok(AuditLogActor {
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
