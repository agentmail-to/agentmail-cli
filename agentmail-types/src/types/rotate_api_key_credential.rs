pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RotateApiKeyCredential {
    #[serde(default)]
    pub value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<CredentialExpiresAt>,
}

impl RotateApiKeyCredential {
    pub fn builder() -> RotateApiKeyCredentialBuilder {
        <RotateApiKeyCredentialBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RotateApiKeyCredentialBuilder {
    value: Option<String>,
    expires_at: Option<CredentialExpiresAt>,
}

impl RotateApiKeyCredentialBuilder {
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn expires_at(mut self, value: CredentialExpiresAt) -> Self {
        self.expires_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RotateApiKeyCredential`].
    /// This method will fail if any of the following fields are not set:
    /// - [`value`](RotateApiKeyCredentialBuilder::value)
    pub fn build(self) -> Result<RotateApiKeyCredential, BuildError> {
        Ok(RotateApiKeyCredential {
            value: self.value.ok_or_else(|| BuildError::missing_field("value"))?,
            expires_at: self.expires_at,
        })
    }
}
