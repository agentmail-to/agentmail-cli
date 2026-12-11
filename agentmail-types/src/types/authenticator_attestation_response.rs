pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AuthenticatorAttestationResponse {
    #[serde(rename = "clientDataJSON")]
    #[serde(default)]
    pub client_data_json: String,
    #[serde(rename = "attestationObject")]
    #[serde(default)]
    pub attestation_object: String,
    #[serde(rename = "authenticatorData")]
    #[serde(default)]
    pub authenticator_data: String,
    #[serde(rename = "publicKey")]
    #[serde(default)]
    pub public_key: String,
    #[serde(rename = "publicKeyAlgorithm")]
    #[serde(default)]
    pub public_key_algorithm: i64,
    #[serde(default)]
    pub transports: Vec<String>,
}

impl AuthenticatorAttestationResponse {
    pub fn builder() -> AuthenticatorAttestationResponseBuilder {
        <AuthenticatorAttestationResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuthenticatorAttestationResponseBuilder {
    client_data_json: Option<String>,
    attestation_object: Option<String>,
    authenticator_data: Option<String>,
    public_key: Option<String>,
    public_key_algorithm: Option<i64>,
    transports: Option<Vec<String>>,
}

impl AuthenticatorAttestationResponseBuilder {
    pub fn client_data_json(mut self, value: impl Into<String>) -> Self {
        self.client_data_json = Some(value.into());
        self
    }

    pub fn attestation_object(mut self, value: impl Into<String>) -> Self {
        self.attestation_object = Some(value.into());
        self
    }

    pub fn authenticator_data(mut self, value: impl Into<String>) -> Self {
        self.authenticator_data = Some(value.into());
        self
    }

    pub fn public_key(mut self, value: impl Into<String>) -> Self {
        self.public_key = Some(value.into());
        self
    }

    pub fn public_key_algorithm(mut self, value: i64) -> Self {
        self.public_key_algorithm = Some(value);
        self
    }

    pub fn transports(mut self, value: Vec<String>) -> Self {
        self.transports = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AuthenticatorAttestationResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`client_data_json`](AuthenticatorAttestationResponseBuilder::client_data_json)
    /// - [`attestation_object`](AuthenticatorAttestationResponseBuilder::attestation_object)
    /// - [`authenticator_data`](AuthenticatorAttestationResponseBuilder::authenticator_data)
    /// - [`public_key`](AuthenticatorAttestationResponseBuilder::public_key)
    /// - [`public_key_algorithm`](AuthenticatorAttestationResponseBuilder::public_key_algorithm)
    /// - [`transports`](AuthenticatorAttestationResponseBuilder::transports)
    pub fn build(self) -> Result<AuthenticatorAttestationResponse, BuildError> {
        Ok(AuthenticatorAttestationResponse {
            client_data_json: self.client_data_json.ok_or_else(|| BuildError::missing_field("client_data_json"))?,
            attestation_object: self.attestation_object.ok_or_else(|| BuildError::missing_field("attestation_object"))?,
            authenticator_data: self.authenticator_data.ok_or_else(|| BuildError::missing_field("authenticator_data"))?,
            public_key: self.public_key.ok_or_else(|| BuildError::missing_field("public_key"))?,
            public_key_algorithm: self.public_key_algorithm.ok_or_else(|| BuildError::missing_field("public_key_algorithm"))?,
            transports: self.transports.ok_or_else(|| BuildError::missing_field("transports"))?,
        })
    }
}
