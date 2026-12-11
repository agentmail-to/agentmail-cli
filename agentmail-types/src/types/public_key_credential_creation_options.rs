pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PublicKeyCredentialCreationOptions {
    #[serde(default)]
    pub rp: PublicKeyCredentialRpEntity,
    #[serde(default)]
    pub user: PublicKeyCredentialUserEntity,
    #[serde(default)]
    pub challenge: String,
    #[serde(rename = "pubKeyCredParams")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pub_key_cred_params: Option<Vec<PublicKeyCredentialParameters>>,
    #[serde(rename = "excludeCredentials")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_credentials: Option<Vec<PublicKeyCredentialDescriptor>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extensions: Option<HashMap<String, serde_json::Value>>,
}

impl PublicKeyCredentialCreationOptions {
    pub fn builder() -> PublicKeyCredentialCreationOptionsBuilder {
        <PublicKeyCredentialCreationOptionsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PublicKeyCredentialCreationOptionsBuilder {
    rp: Option<PublicKeyCredentialRpEntity>,
    user: Option<PublicKeyCredentialUserEntity>,
    challenge: Option<String>,
    pub_key_cred_params: Option<Vec<PublicKeyCredentialParameters>>,
    exclude_credentials: Option<Vec<PublicKeyCredentialDescriptor>>,
    extensions: Option<HashMap<String, serde_json::Value>>,
}

impl PublicKeyCredentialCreationOptionsBuilder {
    pub fn rp(mut self, value: PublicKeyCredentialRpEntity) -> Self {
        self.rp = Some(value);
        self
    }

    pub fn user(mut self, value: PublicKeyCredentialUserEntity) -> Self {
        self.user = Some(value);
        self
    }

    pub fn challenge(mut self, value: impl Into<String>) -> Self {
        self.challenge = Some(value.into());
        self
    }

    pub fn pub_key_cred_params(mut self, value: Vec<PublicKeyCredentialParameters>) -> Self {
        self.pub_key_cred_params = Some(value);
        self
    }

    pub fn exclude_credentials(mut self, value: Vec<PublicKeyCredentialDescriptor>) -> Self {
        self.exclude_credentials = Some(value);
        self
    }

    pub fn extensions(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.extensions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PublicKeyCredentialCreationOptions`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rp`](PublicKeyCredentialCreationOptionsBuilder::rp)
    /// - [`user`](PublicKeyCredentialCreationOptionsBuilder::user)
    /// - [`challenge`](PublicKeyCredentialCreationOptionsBuilder::challenge)
    pub fn build(self) -> Result<PublicKeyCredentialCreationOptions, BuildError> {
        Ok(PublicKeyCredentialCreationOptions {
            rp: self.rp.ok_or_else(|| BuildError::missing_field("rp"))?,
            user: self.user.ok_or_else(|| BuildError::missing_field("user"))?,
            challenge: self.challenge.ok_or_else(|| BuildError::missing_field("challenge"))?,
            pub_key_cred_params: self.pub_key_cred_params,
            exclude_credentials: self.exclude_credentials,
            extensions: self.extensions,
        })
    }
}
