pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateSigningKeyCredential {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<CredentialName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<CredentialKey>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origins: Option<Vec<CredentialOrigin>>,
    pub algorithm: SigningAlgorithm,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<CredentialExpiresAt>,
}

impl CreateSigningKeyCredential {
    pub fn builder() -> CreateSigningKeyCredentialBuilder {
        <CreateSigningKeyCredentialBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSigningKeyCredentialBuilder {
    name: Option<CredentialName>,
    key: Option<CredentialKey>,
    origins: Option<Vec<CredentialOrigin>>,
    algorithm: Option<SigningAlgorithm>,
    private_key: Option<String>,
    expires_at: Option<CredentialExpiresAt>,
}

impl CreateSigningKeyCredentialBuilder {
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

    pub fn algorithm(mut self, value: SigningAlgorithm) -> Self {
        self.algorithm = Some(value);
        self
    }

    pub fn private_key(mut self, value: impl Into<String>) -> Self {
        self.private_key = Some(value.into());
        self
    }

    pub fn expires_at(mut self, value: CredentialExpiresAt) -> Self {
        self.expires_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateSigningKeyCredential`].
    /// This method will fail if any of the following fields are not set:
    /// - [`algorithm`](CreateSigningKeyCredentialBuilder::algorithm)
    pub fn build(self) -> Result<CreateSigningKeyCredential, BuildError> {
        Ok(CreateSigningKeyCredential {
            name: self.name,
            key: self.key,
            origins: self.origins,
            algorithm: self.algorithm.ok_or_else(|| BuildError::missing_field("algorithm"))?,
            private_key: self.private_key,
            expires_at: self.expires_at,
        })
    }
}
