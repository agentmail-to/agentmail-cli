pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RetrieveCredentialRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
}

impl RetrieveCredentialRequest {
    pub fn builder() -> RetrieveCredentialRequestBuilder {
        <RetrieveCredentialRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveCredentialRequestBuilder {
    origin: Option<String>,
}

impl RetrieveCredentialRequestBuilder {
    pub fn origin(mut self, value: impl Into<String>) -> Self {
        self.origin = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RetrieveCredentialRequest`].
    pub fn build(self) -> Result<RetrieveCredentialRequest, BuildError> {
        Ok(RetrieveCredentialRequest {
            origin: self.origin,
        })
    }
}
