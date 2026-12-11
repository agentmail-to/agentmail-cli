pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ApiKeyAuthZero {
    #[serde(flatten)]
    pub api_key_header_auth_fields: ApiKeyHeaderAuth,
    pub r#in: ApiKeyAuthZeroIn,
}

impl ApiKeyAuthZero {
    pub fn builder() -> ApiKeyAuthZeroBuilder {
        <ApiKeyAuthZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ApiKeyAuthZeroBuilder {
    api_key_header_auth_fields: Option<ApiKeyHeaderAuth>,
    r#in: Option<ApiKeyAuthZeroIn>,
}

impl ApiKeyAuthZeroBuilder {
    pub fn api_key_header_auth_fields(mut self, value: ApiKeyHeaderAuth) -> Self {
        self.api_key_header_auth_fields = Some(value);
        self
    }

    pub fn r#in(mut self, value: ApiKeyAuthZeroIn) -> Self {
        self.r#in = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ApiKeyAuthZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`api_key_header_auth_fields`](ApiKeyAuthZeroBuilder::api_key_header_auth_fields)
    /// - [`r#in`](ApiKeyAuthZeroBuilder::r#in)
    pub fn build(self) -> Result<ApiKeyAuthZero, BuildError> {
        Ok(ApiKeyAuthZero {
            api_key_header_auth_fields: self.api_key_header_auth_fields.ok_or_else(|| BuildError::missing_field("api_key_header_auth_fields"))?,
            r#in: self.r#in.ok_or_else(|| BuildError::missing_field("r#in"))?,
        })
    }
}
