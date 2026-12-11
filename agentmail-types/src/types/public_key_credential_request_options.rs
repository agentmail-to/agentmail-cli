pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PublicKeyCredentialRequestOptions {
    #[serde(default)]
    pub challenge: String,
    #[serde(rename = "rpId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rp_id: Option<String>,
    #[serde(rename = "allowCredentials")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_credentials: Option<Vec<PublicKeyCredentialDescriptor>>,
}

impl PublicKeyCredentialRequestOptions {
    pub fn builder() -> PublicKeyCredentialRequestOptionsBuilder {
        <PublicKeyCredentialRequestOptionsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PublicKeyCredentialRequestOptionsBuilder {
    challenge: Option<String>,
    rp_id: Option<String>,
    allow_credentials: Option<Vec<PublicKeyCredentialDescriptor>>,
}

impl PublicKeyCredentialRequestOptionsBuilder {
    pub fn challenge(mut self, value: impl Into<String>) -> Self {
        self.challenge = Some(value.into());
        self
    }

    pub fn rp_id(mut self, value: impl Into<String>) -> Self {
        self.rp_id = Some(value.into());
        self
    }

    pub fn allow_credentials(mut self, value: Vec<PublicKeyCredentialDescriptor>) -> Self {
        self.allow_credentials = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PublicKeyCredentialRequestOptions`].
    /// This method will fail if any of the following fields are not set:
    /// - [`challenge`](PublicKeyCredentialRequestOptionsBuilder::challenge)
    pub fn build(self) -> Result<PublicKeyCredentialRequestOptions, BuildError> {
        Ok(PublicKeyCredentialRequestOptions {
            challenge: self.challenge.ok_or_else(|| BuildError::missing_field("challenge"))?,
            rp_id: self.rp_id,
            allow_credentials: self.allow_credentials,
        })
    }
}
