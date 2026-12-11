pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RegistrationResponse {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "rawId")]
    #[serde(default)]
    pub raw_id: String,
    pub r#type: RegistrationResponseType,
    #[serde(default)]
    pub response: AuthenticatorAttestationResponse,
    #[serde(rename = "authenticatorAttachment")]
    pub authenticator_attachment: RegistrationResponseAuthenticatorAttachment,
    #[serde(rename = "clientExtensionResults")]
    #[serde(default)]
    pub client_extension_results: HashMap<String, serde_json::Value>,
}

impl RegistrationResponse {
    pub fn builder() -> RegistrationResponseBuilder {
        <RegistrationResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RegistrationResponseBuilder {
    id: Option<String>,
    raw_id: Option<String>,
    r#type: Option<RegistrationResponseType>,
    response: Option<AuthenticatorAttestationResponse>,
    authenticator_attachment: Option<RegistrationResponseAuthenticatorAttachment>,
    client_extension_results: Option<HashMap<String, serde_json::Value>>,
}

impl RegistrationResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn raw_id(mut self, value: impl Into<String>) -> Self {
        self.raw_id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: RegistrationResponseType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn response(mut self, value: AuthenticatorAttestationResponse) -> Self {
        self.response = Some(value);
        self
    }

    pub fn authenticator_attachment(mut self, value: RegistrationResponseAuthenticatorAttachment) -> Self {
        self.authenticator_attachment = Some(value);
        self
    }

    pub fn client_extension_results(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.client_extension_results = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RegistrationResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](RegistrationResponseBuilder::id)
    /// - [`raw_id`](RegistrationResponseBuilder::raw_id)
    /// - [`r#type`](RegistrationResponseBuilder::r#type)
    /// - [`response`](RegistrationResponseBuilder::response)
    /// - [`authenticator_attachment`](RegistrationResponseBuilder::authenticator_attachment)
    /// - [`client_extension_results`](RegistrationResponseBuilder::client_extension_results)
    pub fn build(self) -> Result<RegistrationResponse, BuildError> {
        Ok(RegistrationResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            raw_id: self.raw_id.ok_or_else(|| BuildError::missing_field("raw_id"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
            response: self.response.ok_or_else(|| BuildError::missing_field("response"))?,
            authenticator_attachment: self.authenticator_attachment.ok_or_else(|| BuildError::missing_field("authenticator_attachment"))?,
            client_extension_results: self.client_extension_results.ok_or_else(|| BuildError::missing_field("client_extension_results"))?,
        })
    }
}
