pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The error the request returned after the change took effect. Present only when the change
/// was made and the request then failed.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AuditLogError {
    #[serde(default)]
    pub name: ErrorName,
    #[serde(default)]
    pub message: ErrorMessage,
}

impl AuditLogError {
    pub fn builder() -> AuditLogErrorBuilder {
        <AuditLogErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuditLogErrorBuilder {
    name: Option<ErrorName>,
    message: Option<ErrorMessage>,
}

impl AuditLogErrorBuilder {
    pub fn name(mut self, value: ErrorName) -> Self {
        self.name = Some(value);
        self
    }

    pub fn message(mut self, value: ErrorMessage) -> Self {
        self.message = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AuditLogError`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](AuditLogErrorBuilder::name)
    /// - [`message`](AuditLogErrorBuilder::message)
    pub fn build(self) -> Result<AuditLogError, BuildError> {
        Ok(AuditLogError {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            message: self.message.ok_or_else(|| BuildError::missing_field("message"))?,
        })
    }
}
