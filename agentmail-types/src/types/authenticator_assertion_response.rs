pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AuthenticatorAssertionResponse {
    #[serde(rename = "clientDataJSON")]
    #[serde(default)]
    pub client_data_json: String,
    #[serde(rename = "authenticatorData")]
    #[serde(default)]
    pub authenticator_data: String,
    #[serde(default)]
    pub signature: String,
    #[serde(rename = "userHandle")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_handle: Option<String>,
}

impl AuthenticatorAssertionResponse {
    pub fn builder() -> AuthenticatorAssertionResponseBuilder {
        <AuthenticatorAssertionResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuthenticatorAssertionResponseBuilder {
    client_data_json: Option<String>,
    authenticator_data: Option<String>,
    signature: Option<String>,
    user_handle: Option<String>,
}

impl AuthenticatorAssertionResponseBuilder {
    pub fn client_data_json(mut self, value: impl Into<String>) -> Self {
        self.client_data_json = Some(value.into());
        self
    }

    pub fn authenticator_data(mut self, value: impl Into<String>) -> Self {
        self.authenticator_data = Some(value.into());
        self
    }

    pub fn signature(mut self, value: impl Into<String>) -> Self {
        self.signature = Some(value.into());
        self
    }

    pub fn user_handle(mut self, value: impl Into<String>) -> Self {
        self.user_handle = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AuthenticatorAssertionResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`client_data_json`](AuthenticatorAssertionResponseBuilder::client_data_json)
    /// - [`authenticator_data`](AuthenticatorAssertionResponseBuilder::authenticator_data)
    /// - [`signature`](AuthenticatorAssertionResponseBuilder::signature)
    pub fn build(self) -> Result<AuthenticatorAssertionResponse, BuildError> {
        Ok(AuthenticatorAssertionResponse {
            client_data_json: self.client_data_json.ok_or_else(|| BuildError::missing_field("client_data_json"))?,
            authenticator_data: self.authenticator_data.ok_or_else(|| BuildError::missing_field("authenticator_data"))?,
            signature: self.signature.ok_or_else(|| BuildError::missing_field("signature"))?,
            user_handle: self.user_handle,
        })
    }
}
