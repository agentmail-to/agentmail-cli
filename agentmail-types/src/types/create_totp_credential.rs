pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateTotpCredential {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<CredentialName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<CredentialKey>,
    #[serde(default)]
    pub origins: Vec<CredentialOrigin>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub otpauth_uri: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub totp: Option<TotpSettings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<TotpUser>,
}

impl CreateTotpCredential {
    pub fn builder() -> CreateTotpCredentialBuilder {
        <CreateTotpCredentialBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateTotpCredentialBuilder {
    name: Option<CredentialName>,
    key: Option<CredentialKey>,
    origins: Option<Vec<CredentialOrigin>>,
    seed: Option<String>,
    otpauth_uri: Option<String>,
    totp: Option<TotpSettings>,
    user: Option<TotpUser>,
}

impl CreateTotpCredentialBuilder {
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

    pub fn seed(mut self, value: impl Into<String>) -> Self {
        self.seed = Some(value.into());
        self
    }

    pub fn otpauth_uri(mut self, value: impl Into<String>) -> Self {
        self.otpauth_uri = Some(value.into());
        self
    }

    pub fn totp(mut self, value: TotpSettings) -> Self {
        self.totp = Some(value);
        self
    }

    pub fn user(mut self, value: TotpUser) -> Self {
        self.user = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateTotpCredential`].
    /// This method will fail if any of the following fields are not set:
    /// - [`origins`](CreateTotpCredentialBuilder::origins)
    pub fn build(self) -> Result<CreateTotpCredential, BuildError> {
        Ok(CreateTotpCredential {
            name: self.name,
            key: self.key,
            origins: self.origins.ok_or_else(|| BuildError::missing_field("origins"))?,
            seed: self.seed,
            otpauth_uri: self.otpauth_uri,
            totp: self.totp,
            user: self.user,
        })
    }
}
