pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProxyCredentialResponse {
    #[serde(default)]
    pub status: i64,
    #[serde(default)]
    pub headers: HashMap<String, String>,
    #[serde(default)]
    pub body: String,
    pub body_encoding: ProxyBodyEncoding,
}

impl ProxyCredentialResponse {
    pub fn builder() -> ProxyCredentialResponseBuilder {
        <ProxyCredentialResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProxyCredentialResponseBuilder {
    status: Option<i64>,
    headers: Option<HashMap<String, String>>,
    body: Option<String>,
    body_encoding: Option<ProxyBodyEncoding>,
}

impl ProxyCredentialResponseBuilder {
    pub fn status(mut self, value: i64) -> Self {
        self.status = Some(value);
        self
    }

    pub fn headers(mut self, value: HashMap<String, String>) -> Self {
        self.headers = Some(value);
        self
    }

    pub fn body(mut self, value: impl Into<String>) -> Self {
        self.body = Some(value.into());
        self
    }

    pub fn body_encoding(mut self, value: ProxyBodyEncoding) -> Self {
        self.body_encoding = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProxyCredentialResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](ProxyCredentialResponseBuilder::status)
    /// - [`headers`](ProxyCredentialResponseBuilder::headers)
    /// - [`body`](ProxyCredentialResponseBuilder::body)
    /// - [`body_encoding`](ProxyCredentialResponseBuilder::body_encoding)
    pub fn build(self) -> Result<ProxyCredentialResponse, BuildError> {
        Ok(ProxyCredentialResponse {
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            headers: self.headers.ok_or_else(|| BuildError::missing_field("headers"))?,
            body: self.body.ok_or_else(|| BuildError::missing_field("body"))?,
            body_encoding: self.body_encoding.ok_or_else(|| BuildError::missing_field("body_encoding"))?,
        })
    }
}
