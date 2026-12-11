pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SignCredentialResponse {
    pub r#type: SignCredentialResponseType,
    #[serde(default)]
    pub signature: String,
    pub algorithm: SigningAlgorithm,
    #[serde(default)]
    pub version: i64,
}

impl SignCredentialResponse {
    pub fn builder() -> SignCredentialResponseBuilder {
        <SignCredentialResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SignCredentialResponseBuilder {
    r#type: Option<SignCredentialResponseType>,
    signature: Option<String>,
    algorithm: Option<SigningAlgorithm>,
    version: Option<i64>,
}

impl SignCredentialResponseBuilder {
    pub fn r#type(mut self, value: SignCredentialResponseType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn signature(mut self, value: impl Into<String>) -> Self {
        self.signature = Some(value.into());
        self
    }

    pub fn algorithm(mut self, value: SigningAlgorithm) -> Self {
        self.algorithm = Some(value);
        self
    }

    pub fn version(mut self, value: i64) -> Self {
        self.version = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SignCredentialResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](SignCredentialResponseBuilder::r#type)
    /// - [`signature`](SignCredentialResponseBuilder::signature)
    /// - [`algorithm`](SignCredentialResponseBuilder::algorithm)
    /// - [`version`](SignCredentialResponseBuilder::version)
    pub fn build(self) -> Result<SignCredentialResponse, BuildError> {
        Ok(SignCredentialResponse {
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
            signature: self.signature.ok_or_else(|| BuildError::missing_field("signature"))?,
            algorithm: self.algorithm.ok_or_else(|| BuildError::missing_field("algorithm"))?,
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
        })
    }
}
