pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateCredentialRequestZero {
    #[serde(flatten)]
    pub create_password_credential_fields: CreatePasswordCredential,
    pub r#type: CreateCredentialRequestZeroType,
}

impl CreateCredentialRequestZero {
    pub fn builder() -> CreateCredentialRequestZeroBuilder {
        <CreateCredentialRequestZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCredentialRequestZeroBuilder {
    create_password_credential_fields: Option<CreatePasswordCredential>,
    r#type: Option<CreateCredentialRequestZeroType>,
}

impl CreateCredentialRequestZeroBuilder {
    pub fn create_password_credential_fields(mut self, value: CreatePasswordCredential) -> Self {
        self.create_password_credential_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: CreateCredentialRequestZeroType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateCredentialRequestZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`create_password_credential_fields`](CreateCredentialRequestZeroBuilder::create_password_credential_fields)
    /// - [`r#type`](CreateCredentialRequestZeroBuilder::r#type)
    pub fn build(self) -> Result<CreateCredentialRequestZero, BuildError> {
        Ok(CreateCredentialRequestZero {
            create_password_credential_fields: self.create_password_credential_fields.ok_or_else(|| BuildError::missing_field("create_password_credential_fields"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
