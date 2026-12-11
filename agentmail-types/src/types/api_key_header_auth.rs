pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ApiKeyHeaderAuth {
    #[serde(default)]
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
}

impl ApiKeyHeaderAuth {
    pub fn builder() -> ApiKeyHeaderAuthBuilder {
        <ApiKeyHeaderAuthBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ApiKeyHeaderAuthBuilder {
    name: Option<String>,
    prefix: Option<String>,
}

impl ApiKeyHeaderAuthBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn prefix(mut self, value: impl Into<String>) -> Self {
        self.prefix = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ApiKeyHeaderAuth`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](ApiKeyHeaderAuthBuilder::name)
    pub fn build(self) -> Result<ApiKeyHeaderAuth, BuildError> {
        Ok(ApiKeyHeaderAuth {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            prefix: self.prefix,
        })
    }
}
