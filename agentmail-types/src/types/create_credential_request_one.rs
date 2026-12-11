pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateCredentialRequestOne {
    #[serde(flatten)]
    pub create_totp_credential_fields: CreateTotpCredential,
    pub r#type: CreateCredentialRequestOneType,
}

impl CreateCredentialRequestOne {
    pub fn builder() -> CreateCredentialRequestOneBuilder {
        <CreateCredentialRequestOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCredentialRequestOneBuilder {
    create_totp_credential_fields: Option<CreateTotpCredential>,
    r#type: Option<CreateCredentialRequestOneType>,
}

impl CreateCredentialRequestOneBuilder {
    pub fn create_totp_credential_fields(mut self, value: CreateTotpCredential) -> Self {
        self.create_totp_credential_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: CreateCredentialRequestOneType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateCredentialRequestOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`create_totp_credential_fields`](CreateCredentialRequestOneBuilder::create_totp_credential_fields)
    /// - [`r#type`](CreateCredentialRequestOneBuilder::r#type)
    pub fn build(self) -> Result<CreateCredentialRequestOne, BuildError> {
        Ok(CreateCredentialRequestOne {
            create_totp_credential_fields: self.create_totp_credential_fields.ok_or_else(|| BuildError::missing_field("create_totp_credential_fields"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
