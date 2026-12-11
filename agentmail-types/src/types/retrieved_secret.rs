pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RetrievedSecret {
    #[serde(default)]
    pub value: String,
}

impl RetrievedSecret {
    pub fn builder() -> RetrievedSecretBuilder {
        <RetrievedSecretBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrievedSecretBuilder {
    value: Option<String>,
}

impl RetrievedSecretBuilder {
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RetrievedSecret`].
    /// This method will fail if any of the following fields are not set:
    /// - [`value`](RetrievedSecretBuilder::value)
    pub fn build(self) -> Result<RetrievedSecret, BuildError> {
        Ok(RetrievedSecret {
            value: self.value.ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
