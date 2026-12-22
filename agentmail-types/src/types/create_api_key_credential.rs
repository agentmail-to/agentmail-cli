pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateApiKeyCredential {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<CredentialName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<CredentialKey>,
    #[serde(default)]
    pub origins: Vec<CredentialOrigin>,
    #[serde(default)]
    pub value: String,
    pub auth: ApiKeyAuth,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<CredentialExpiresAt>,
}

impl CreateApiKeyCredential {
    pub fn builder() -> CreateApiKeyCredentialBuilder {
        <CreateApiKeyCredentialBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateApiKeyCredentialBuilder {
    name: Option<CredentialName>,
    key: Option<CredentialKey>,
    origins: Option<Vec<CredentialOrigin>>,
    value: Option<String>,
    auth: Option<ApiKeyAuth>,
    expires_at: Option<CredentialExpiresAt>,
}

impl CreateApiKeyCredentialBuilder {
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

    pub fn auth(mut self, value: ApiKeyAuth) -> Self {
        self.auth = Some(value);
        self
    }

    pub fn expires_at(mut self, value: CredentialExpiresAt) -> Self {
        self.expires_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateApiKeyCredential`].
    /// This method will fail if any of the following fields are not set:
    /// - [`origins`](CreateApiKeyCredentialBuilder::origins)
    /// - [`value`](CreateApiKeyCredentialBuilder::value)
    /// - [`auth`](CreateApiKeyCredentialBuilder::auth)
    pub fn build(self) -> Result<CreateApiKeyCredential, BuildError> {
        Ok(CreateApiKeyCredential {
            name: self.name,
            key: self.key,
            origins: self.origins.ok_or_else(|| BuildError::missing_field("origins"))?,
            value: self.value.ok_or_else(|| BuildError::missing_field("value"))?,
            auth: self.auth.ok_or_else(|| BuildError::missing_field("auth"))?,
            expires_at: self.expires_at,
        })
    }
}
