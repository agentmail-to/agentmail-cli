pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CredentialRp {
    #[serde(default)]
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl CredentialRp {
    pub fn builder() -> CredentialRpBuilder {
        <CredentialRpBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CredentialRpBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl CredentialRpBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CredentialRp`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](CredentialRpBuilder::id)
    pub fn build(self) -> Result<CredentialRp, BuildError> {
        Ok(CredentialRp {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name,
        })
    }
}
