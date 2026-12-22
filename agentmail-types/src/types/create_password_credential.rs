pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreatePasswordCredential {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<CredentialName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<CredentialKey>,
    #[serde(default)]
    pub origins: Vec<CredentialOrigin>,
    #[serde(default)]
    pub user: PasswordUser,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<CredentialExpiresAt>,
}

impl CreatePasswordCredential {
    pub fn builder() -> CreatePasswordCredentialBuilder {
        <CreatePasswordCredentialBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreatePasswordCredentialBuilder {
    name: Option<CredentialName>,
    key: Option<CredentialKey>,
    origins: Option<Vec<CredentialOrigin>>,
    user: Option<PasswordUser>,
    password: Option<String>,
    expires_at: Option<CredentialExpiresAt>,
}

impl CreatePasswordCredentialBuilder {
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

    pub fn user(mut self, value: PasswordUser) -> Self {
        self.user = Some(value);
        self
    }

    pub fn password(mut self, value: impl Into<String>) -> Self {
        self.password = Some(value.into());
        self
    }

    pub fn expires_at(mut self, value: CredentialExpiresAt) -> Self {
        self.expires_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreatePasswordCredential`].
    /// This method will fail if any of the following fields are not set:
    /// - [`origins`](CreatePasswordCredentialBuilder::origins)
    /// - [`user`](CreatePasswordCredentialBuilder::user)
    pub fn build(self) -> Result<CreatePasswordCredential, BuildError> {
        Ok(CreatePasswordCredential {
            name: self.name,
            key: self.key,
            origins: self.origins.ok_or_else(|| BuildError::missing_field("origins"))?,
            user: self.user.ok_or_else(|| BuildError::missing_field("user"))?,
            password: self.password,
            expires_at: self.expires_at,
        })
    }
}
