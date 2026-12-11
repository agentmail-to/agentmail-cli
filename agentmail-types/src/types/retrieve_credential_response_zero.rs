pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RetrieveCredentialResponseZero {
    #[serde(flatten)]
    pub retrieved_password_fields: RetrievedPassword,
    pub r#type: RetrieveCredentialResponseZeroType,
}

impl RetrieveCredentialResponseZero {
    pub fn builder() -> RetrieveCredentialResponseZeroBuilder {
        <RetrieveCredentialResponseZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveCredentialResponseZeroBuilder {
    retrieved_password_fields: Option<RetrievedPassword>,
    r#type: Option<RetrieveCredentialResponseZeroType>,
}

impl RetrieveCredentialResponseZeroBuilder {
    pub fn retrieved_password_fields(mut self, value: RetrievedPassword) -> Self {
        self.retrieved_password_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: RetrieveCredentialResponseZeroType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RetrieveCredentialResponseZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`retrieved_password_fields`](RetrieveCredentialResponseZeroBuilder::retrieved_password_fields)
    /// - [`r#type`](RetrieveCredentialResponseZeroBuilder::r#type)
    pub fn build(self) -> Result<RetrieveCredentialResponseZero, BuildError> {
        Ok(RetrieveCredentialResponseZero {
            retrieved_password_fields: self.retrieved_password_fields.ok_or_else(|| BuildError::missing_field("retrieved_password_fields"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
