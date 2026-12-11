pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProxyCredentialRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<ProxyMethod>,
    #[serde(default)]
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<HashMap<String, Option<String>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

impl ProxyCredentialRequest {
    pub fn builder() -> ProxyCredentialRequestBuilder {
        <ProxyCredentialRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProxyCredentialRequestBuilder {
    method: Option<ProxyMethod>,
    url: Option<String>,
    headers: Option<HashMap<String, Option<String>>>,
    body: Option<String>,
}

impl ProxyCredentialRequestBuilder {
    pub fn method(mut self, value: ProxyMethod) -> Self {
        self.method = Some(value);
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn headers(mut self, value: HashMap<String, Option<String>>) -> Self {
        self.headers = Some(value);
        self
    }

    pub fn body(mut self, value: impl Into<String>) -> Self {
        self.body = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProxyCredentialRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`url`](ProxyCredentialRequestBuilder::url)
    pub fn build(self) -> Result<ProxyCredentialRequest, BuildError> {
        Ok(ProxyCredentialRequest {
            method: self.method,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
            headers: self.headers,
            body: self.body,
        })
    }
}
