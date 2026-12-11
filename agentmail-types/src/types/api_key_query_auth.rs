pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ApiKeyQueryAuth {
    #[serde(default)]
    pub name: String,
}

impl ApiKeyQueryAuth {
    pub fn builder() -> ApiKeyQueryAuthBuilder {
        <ApiKeyQueryAuthBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ApiKeyQueryAuthBuilder {
    name: Option<String>,
}

impl ApiKeyQueryAuthBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ApiKeyQueryAuth`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](ApiKeyQueryAuthBuilder::name)
    pub fn build(self) -> Result<ApiKeyQueryAuth, BuildError> {
        Ok(ApiKeyQueryAuth {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
