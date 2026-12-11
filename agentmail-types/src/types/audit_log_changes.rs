pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// What an update changed.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AuditLogChanges {
    /// Names of the fields the change set.
    #[serde(default)]
    pub fields: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<AuditLogChangeValues>,
}

impl AuditLogChanges {
    pub fn builder() -> AuditLogChangesBuilder {
        <AuditLogChangesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuditLogChangesBuilder {
    fields: Option<Vec<String>>,
    values: Option<AuditLogChangeValues>,
}

impl AuditLogChangesBuilder {
    pub fn fields(mut self, value: Vec<String>) -> Self {
        self.fields = Some(value);
        self
    }

    pub fn values(mut self, value: AuditLogChangeValues) -> Self {
        self.values = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AuditLogChanges`].
    /// This method will fail if any of the following fields are not set:
    /// - [`fields`](AuditLogChangesBuilder::fields)
    pub fn build(self) -> Result<AuditLogChanges, BuildError> {
        Ok(AuditLogChanges {
            fields: self.fields.ok_or_else(|| BuildError::missing_field("fields"))?,
            values: self.values,
        })
    }
}
