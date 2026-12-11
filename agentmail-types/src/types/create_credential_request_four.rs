pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateCredentialRequestFour {
    #[serde(flatten)]
    pub create_api_key_credential_fields: CreateApiKeyCredential,
    pub r#type: CreateCredentialRequestFourType,
}

impl CreateCredentialRequestFour {
    pub fn builder() -> CreateCredentialRequestFourBuilder {
        <CreateCredentialRequestFourBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCredentialRequestFourBuilder {
    create_api_key_credential_fields: Option<CreateApiKeyCredential>,
    r#type: Option<CreateCredentialRequestFourType>,
}

impl CreateCredentialRequestFourBuilder {
    pub fn create_api_key_credential_fields(mut self, value: CreateApiKeyCredential) -> Self {
        self.create_api_key_credential_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: CreateCredentialRequestFourType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateCredentialRequestFour`].
    /// This method will fail if any of the following fields are not set:
    /// - [`create_api_key_credential_fields`](CreateCredentialRequestFourBuilder::create_api_key_credential_fields)
    /// - [`r#type`](CreateCredentialRequestFourBuilder::r#type)
    pub fn build(self) -> Result<CreateCredentialRequestFour, BuildError> {
        Ok(CreateCredentialRequestFour {
            create_api_key_credential_fields: self.create_api_key_credential_fields.ok_or_else(|| BuildError::missing_field("create_api_key_credential_fields"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
