pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateCredentialRequestTwo {
    #[serde(flatten)]
    pub create_secret_credential_fields: CreateSecretCredential,
    pub r#type: CreateCredentialRequestTwoType,
}

impl CreateCredentialRequestTwo {
    pub fn builder() -> CreateCredentialRequestTwoBuilder {
        <CreateCredentialRequestTwoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCredentialRequestTwoBuilder {
    create_secret_credential_fields: Option<CreateSecretCredential>,
    r#type: Option<CreateCredentialRequestTwoType>,
}

impl CreateCredentialRequestTwoBuilder {
    pub fn create_secret_credential_fields(mut self, value: CreateSecretCredential) -> Self {
        self.create_secret_credential_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: CreateCredentialRequestTwoType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateCredentialRequestTwo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`create_secret_credential_fields`](CreateCredentialRequestTwoBuilder::create_secret_credential_fields)
    /// - [`r#type`](CreateCredentialRequestTwoBuilder::r#type)
    pub fn build(self) -> Result<CreateCredentialRequestTwo, BuildError> {
        Ok(CreateCredentialRequestTwo {
            create_secret_credential_fields: self.create_secret_credential_fields.ok_or_else(|| BuildError::missing_field("create_secret_credential_fields"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
