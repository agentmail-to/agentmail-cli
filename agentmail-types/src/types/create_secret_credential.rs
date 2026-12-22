pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateSecretCredential {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<CredentialName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<CredentialKey>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origins: Option<Vec<CredentialOrigin>>,
    #[serde(default)]
    pub value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<CredentialExpiresAt>,
}

impl CreateSecretCredential {
    pub fn builder() -> CreateSecretCredentialBuilder {
        <CreateSecretCredentialBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSecretCredentialBuilder {
    name: Option<CredentialName>,
    key: Option<CredentialKey>,
    origins: Option<Vec<CredentialOrigin>>,
    value: Option<String>,
    expires_at: Option<CredentialExpiresAt>,
}

impl CreateSecretCredentialBuilder {
    pub fn name(mut self, value: CredentialName) -> Self {
        self.name = Some(value);
        self
    }

    pub fn key(mut self, value: CredentialKey) -> Self {
        self.key = Some(value);
        self
    }

    pub fn origins(mut self, value: Vec<CredentialOrigin>) -> Self {
        self.origins = Some(value);
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn expires_at(mut self, value: CredentialExpiresAt) -> Self {
        self.expires_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateSecretCredential`].
    /// This method will fail if any of the following fields are not set:
    /// - [`value`](CreateSecretCredentialBuilder::value)
    pub fn build(self) -> Result<CreateSecretCredential, BuildError> {
        Ok(CreateSecretCredential {
            name: self.name,
            key: self.key,
            origins: self.origins,
            value: self.value.ok_or_else(|| BuildError::missing_field("value"))?,
            expires_at: self.expires_at,
        })
    }
}
