pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PublicKeyCredentialUserEntity {
    #[serde(default)]
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "displayName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

impl PublicKeyCredentialUserEntity {
    pub fn builder() -> PublicKeyCredentialUserEntityBuilder {
        <PublicKeyCredentialUserEntityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PublicKeyCredentialUserEntityBuilder {
    id: Option<String>,
    name: Option<String>,
    display_name: Option<String>,
}

impl PublicKeyCredentialUserEntityBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PublicKeyCredentialUserEntity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](PublicKeyCredentialUserEntityBuilder::id)
    pub fn build(self) -> Result<PublicKeyCredentialUserEntity, BuildError> {
        Ok(PublicKeyCredentialUserEntity {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name,
            display_name: self.display_name,
        })
    }
}
