pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ApiKeyAuthOne {
    #[serde(flatten)]
    pub api_key_query_auth_fields: ApiKeyQueryAuth,
    pub r#in: ApiKeyAuthOneIn,
}

impl ApiKeyAuthOne {
    pub fn builder() -> ApiKeyAuthOneBuilder {
        <ApiKeyAuthOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ApiKeyAuthOneBuilder {
    api_key_query_auth_fields: Option<ApiKeyQueryAuth>,
    r#in: Option<ApiKeyAuthOneIn>,
}

impl ApiKeyAuthOneBuilder {
    pub fn api_key_query_auth_fields(mut self, value: ApiKeyQueryAuth) -> Self {
        self.api_key_query_auth_fields = Some(value);
        self
    }

    pub fn r#in(mut self, value: ApiKeyAuthOneIn) -> Self {
        self.r#in = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ApiKeyAuthOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`api_key_query_auth_fields`](ApiKeyAuthOneBuilder::api_key_query_auth_fields)
    /// - [`r#in`](ApiKeyAuthOneBuilder::r#in)
    pub fn build(self) -> Result<ApiKeyAuthOne, BuildError> {
        Ok(ApiKeyAuthOne {
            api_key_query_auth_fields: self.api_key_query_auth_fields.ok_or_else(|| BuildError::missing_field("api_key_query_auth_fields"))?,
            r#in: self.r#in.ok_or_else(|| BuildError::missing_field("r#in"))?,
        })
    }
}
