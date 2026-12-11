pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AuthenticationResponse {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "rawId")]
    #[serde(default)]
    pub raw_id: String,
    pub r#type: AuthenticationResponseType,
    #[serde(default)]
    pub response: AuthenticatorAssertionResponse,
    #[serde(rename = "authenticatorAttachment")]
    pub authenticator_attachment: AuthenticationResponseAuthenticatorAttachment,
    #[serde(rename = "clientExtensionResults")]
    #[serde(default)]
    pub client_extension_results: HashMap<String, serde_json::Value>,
}

impl AuthenticationResponse {
    pub fn builder() -> AuthenticationResponseBuilder {
        <AuthenticationResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuthenticationResponseBuilder {
    id: Option<String>,
    raw_id: Option<String>,
    r#type: Option<AuthenticationResponseType>,
    response: Option<AuthenticatorAssertionResponse>,
    authenticator_attachment: Option<AuthenticationResponseAuthenticatorAttachment>,
    client_extension_results: Option<HashMap<String, serde_json::Value>>,
}

impl AuthenticationResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn raw_id(mut self, value: impl Into<String>) -> Self {
        self.raw_id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: AuthenticationResponseType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn response(mut self, value: AuthenticatorAssertionResponse) -> Self {
        self.response = Some(value);
        self
    }

    pub fn authenticator_attachment(mut self, value: AuthenticationResponseAuthenticatorAttachment) -> Self {
        self.authenticator_attachment = Some(value);
        self
    }

    pub fn client_extension_results(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.client_extension_results = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AuthenticationResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AuthenticationResponseBuilder::id)
    /// - [`raw_id`](AuthenticationResponseBuilder::raw_id)
    /// - [`r#type`](AuthenticationResponseBuilder::r#type)
    /// - [`response`](AuthenticationResponseBuilder::response)
    /// - [`authenticator_attachment`](AuthenticationResponseBuilder::authenticator_attachment)
    /// - [`client_extension_results`](AuthenticationResponseBuilder::client_extension_results)
    pub fn build(self) -> Result<AuthenticationResponse, BuildError> {
        Ok(AuthenticationResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            raw_id: self.raw_id.ok_or_else(|| BuildError::missing_field("raw_id"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
            response: self.response.ok_or_else(|| BuildError::missing_field("response"))?,
            authenticator_attachment: self.authenticator_attachment.ok_or_else(|| BuildError::missing_field("authenticator_attachment"))?,
            client_extension_results: self.client_extension_results.ok_or_else(|| BuildError::missing_field("client_extension_results"))?,
        })
    }
}
