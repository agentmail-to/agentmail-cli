pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RotatePasswordCredential {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<CredentialExpiresAt>,
}

impl RotatePasswordCredential {
    pub fn builder() -> RotatePasswordCredentialBuilder {
        <RotatePasswordCredentialBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RotatePasswordCredentialBuilder {
    password: Option<String>,
    expires_at: Option<CredentialExpiresAt>,
}

impl RotatePasswordCredentialBuilder {
    pub fn password(mut self, value: impl Into<String>) -> Self {
        self.password = Some(value.into());
        self
    }

    pub fn expires_at(mut self, value: CredentialExpiresAt) -> Self {
        self.expires_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RotatePasswordCredential`].
    pub fn build(self) -> Result<RotatePasswordCredential, BuildError> {
        Ok(RotatePasswordCredential {
            password: self.password,
            expires_at: self.expires_at,
        })
    }
}
