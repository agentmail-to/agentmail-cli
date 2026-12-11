pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RotateSigningKeyCredential {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<CredentialExpiresAt>,
}

impl RotateSigningKeyCredential {
    pub fn builder() -> RotateSigningKeyCredentialBuilder {
        <RotateSigningKeyCredentialBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RotateSigningKeyCredentialBuilder {
    private_key: Option<String>,
    expires_at: Option<CredentialExpiresAt>,
}

impl RotateSigningKeyCredentialBuilder {
    pub fn private_key(mut self, value: impl Into<String>) -> Self {
        self.private_key = Some(value.into());
        self
    }

    pub fn expires_at(mut self, value: CredentialExpiresAt) -> Self {
        self.expires_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RotateSigningKeyCredential`].
    pub fn build(self) -> Result<RotateSigningKeyCredential, BuildError> {
        Ok(RotateSigningKeyCredential {
            private_key: self.private_key,
            expires_at: self.expires_at,
        })
    }
}
