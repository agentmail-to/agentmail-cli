pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SignCredentialRequest {
    #[serde(default)]
    pub data: String,
}

impl SignCredentialRequest {
    pub fn builder() -> SignCredentialRequestBuilder {
        <SignCredentialRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SignCredentialRequestBuilder {
    data: Option<String>,
}

impl SignCredentialRequestBuilder {
    pub fn data(mut self, value: impl Into<String>) -> Self {
        self.data = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SignCredentialRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](SignCredentialRequestBuilder::data)
    pub fn build(self) -> Result<SignCredentialRequest, BuildError> {
        Ok(SignCredentialRequest {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
