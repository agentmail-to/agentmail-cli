pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RetrieveCredentialResponseOne {
    #[serde(flatten)]
    pub retrieved_totp_fields: RetrievedTotp,
    pub r#type: RetrieveCredentialResponseOneType,
}

impl RetrieveCredentialResponseOne {
    pub fn builder() -> RetrieveCredentialResponseOneBuilder {
        <RetrieveCredentialResponseOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrieveCredentialResponseOneBuilder {
    retrieved_totp_fields: Option<RetrievedTotp>,
    r#type: Option<RetrieveCredentialResponseOneType>,
}

impl RetrieveCredentialResponseOneBuilder {
    pub fn retrieved_totp_fields(mut self, value: RetrievedTotp) -> Self {
        self.retrieved_totp_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: RetrieveCredentialResponseOneType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RetrieveCredentialResponseOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`retrieved_totp_fields`](RetrieveCredentialResponseOneBuilder::retrieved_totp_fields)
    /// - [`r#type`](RetrieveCredentialResponseOneBuilder::r#type)
    pub fn build(self) -> Result<RetrieveCredentialResponseOne, BuildError> {
        Ok(RetrieveCredentialResponseOne {
            retrieved_totp_fields: self.retrieved_totp_fields.ok_or_else(|| BuildError::missing_field("retrieved_totp_fields"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
