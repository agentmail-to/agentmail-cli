pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A resource the change applied to.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AuditLogTarget {
    /// Kind of resource, such as `inbox`, `pod`, `api_key`, `domain`, `webhook`, or
    /// `organization`. Usually the resource named in `action`.
    #[serde(default)]
    pub r#type: String,
    /// Public ID of the resource, such as the `inbox_id` or `api_key_id`.
    #[serde(default)]
    pub id: String,
}

impl AuditLogTarget {
    pub fn builder() -> AuditLogTargetBuilder {
        <AuditLogTargetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuditLogTargetBuilder {
    r#type: Option<String>,
    id: Option<String>,
}

impl AuditLogTargetBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AuditLogTarget`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](AuditLogTargetBuilder::r#type)
    /// - [`id`](AuditLogTargetBuilder::id)
    pub fn build(self) -> Result<AuditLogTarget, BuildError> {
        Ok(AuditLogTarget {
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
