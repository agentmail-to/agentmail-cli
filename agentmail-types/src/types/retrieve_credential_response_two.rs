pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RetrieveCredentialResponseTwo {
    #[serde(flatten)]
    pub retrieved_secret_fields: RetrievedSecret,
    pub r#type: RetrieveCredentialResponseTwoType,
}

impl RetrieveCredentialResponseTwo {
    pub fn builder() -> RetrieveCredentialResponseTwoBuilder {
        <RetrieveCredentialResponseTwoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveCredentialResponseTwoBuilder {
    retrieved_secret_fields: Option<RetrievedSecret>,
    r#type: Option<RetrieveCredentialResponseTwoType>,
}

impl RetrieveCredentialResponseTwoBuilder {
    pub fn retrieved_secret_fields(mut self, value: RetrievedSecret) -> Self {
        self.retrieved_secret_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: RetrieveCredentialResponseTwoType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RetrieveCredentialResponseTwo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`retrieved_secret_fields`](RetrieveCredentialResponseTwoBuilder::retrieved_secret_fields)
    /// - [`r#type`](RetrieveCredentialResponseTwoBuilder::r#type)
    pub fn build(self) -> Result<RetrieveCredentialResponseTwo, BuildError> {
        Ok(RetrieveCredentialResponseTwo {
            retrieved_secret_fields: self.retrieved_secret_fields.ok_or_else(|| BuildError::missing_field("retrieved_secret_fields"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
