pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct RegisterPasskeyRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<CredentialName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<CredentialKey>,
    #[serde(default)]
    pub origin: String,
    #[serde(default)]
    pub options: PublicKeyCredentialCreationOptions,
}

impl RegisterPasskeyRequest {
    pub fn builder() -> RegisterPasskeyRequestBuilder {
        <RegisterPasskeyRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RegisterPasskeyRequestBuilder {
    name: Option<CredentialName>,
    key: Option<CredentialKey>,
    origin: Option<String>,
    options: Option<PublicKeyCredentialCreationOptions>,
}

impl RegisterPasskeyRequestBuilder {
    pub fn name(mut self, value: CredentialName) -> Self {
        self.name = Some(value);
        self
    }

    pub fn key(mut self, value: CredentialKey) -> Self {
        self.key = Some(value);
        self
    }

    pub fn origin(mut self, value: impl Into<String>) -> Self {
        self.origin = Some(value.into());
        self
    }

    pub fn options(mut self, value: PublicKeyCredentialCreationOptions) -> Self {
        self.options = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RegisterPasskeyRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`origin`](RegisterPasskeyRequestBuilder::origin)
    /// - [`options`](RegisterPasskeyRequestBuilder::options)
    pub fn build(self) -> Result<RegisterPasskeyRequest, BuildError> {
        Ok(RegisterPasskeyRequest {
            name: self.name,
            key: self.key,
            origin: self.origin.ok_or_else(|| BuildError::missing_field("origin"))?,
            options: self.options.ok_or_else(|| BuildError::missing_field("options"))?,
        })
    }
}
