pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CredentialPublicKey {
    #[serde(default)]
    pub algorithm: String,
    #[serde(default)]
    pub jwk: HashMap<String, serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webauthn_id: Option<String>,
}

impl CredentialPublicKey {
    pub fn builder() -> CredentialPublicKeyBuilder {
        <CredentialPublicKeyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CredentialPublicKeyBuilder {
    algorithm: Option<String>,
    jwk: Option<HashMap<String, serde_json::Value>>,
    webauthn_id: Option<String>,
}

impl CredentialPublicKeyBuilder {
    pub fn algorithm(mut self, value: impl Into<String>) -> Self {
        self.algorithm = Some(value.into());
        self
    }

    pub fn jwk(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.jwk = Some(value);
        self
    }

    pub fn webauthn_id(mut self, value: impl Into<String>) -> Self {
        self.webauthn_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CredentialPublicKey`].
    /// This method will fail if any of the following fields are not set:
    /// - [`algorithm`](CredentialPublicKeyBuilder::algorithm)
    /// - [`jwk`](CredentialPublicKeyBuilder::jwk)
    pub fn build(self) -> Result<CredentialPublicKey, BuildError> {
        Ok(CredentialPublicKey {
            algorithm: self.algorithm.ok_or_else(|| BuildError::missing_field("algorithm"))?,
            jwk: self.jwk.ok_or_else(|| BuildError::missing_field("jwk"))?,
            webauthn_id: self.webauthn_id,
        })
    }
}
