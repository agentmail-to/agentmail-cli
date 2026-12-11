pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AssertCredentialRequest {
    #[serde(default)]
    pub origin: String,
    #[serde(default)]
    pub options: PublicKeyCredentialRequestOptions,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_id: Option<CredentialId>,
}

impl AssertCredentialRequest {
    pub fn builder() -> AssertCredentialRequestBuilder {
        <AssertCredentialRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AssertCredentialRequestBuilder {
    origin: Option<String>,
    options: Option<PublicKeyCredentialRequestOptions>,
    credential_id: Option<CredentialId>,
}

impl AssertCredentialRequestBuilder {
    pub fn origin(mut self, value: impl Into<String>) -> Self {
        self.origin = Some(value.into());
        self
    }

    pub fn options(mut self, value: PublicKeyCredentialRequestOptions) -> Self {
        self.options = Some(value);
        self
    }

    pub fn credential_id(mut self, value: CredentialId) -> Self {
        self.credential_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AssertCredentialRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`origin`](AssertCredentialRequestBuilder::origin)
    /// - [`options`](AssertCredentialRequestBuilder::options)
    pub fn build(self) -> Result<AssertCredentialRequest, BuildError> {
        Ok(AssertCredentialRequest {
            origin: self.origin.ok_or_else(|| BuildError::missing_field("origin"))?,
            options: self.options.ok_or_else(|| BuildError::missing_field("options"))?,
            credential_id: self.credential_id,
        })
    }
}
