pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateCredentialRequestThree {
    #[serde(flatten)]
    pub create_signing_key_credential_fields: CreateSigningKeyCredential,
    pub r#type: CreateCredentialRequestThreeType,
}

impl CreateCredentialRequestThree {
    pub fn builder() -> CreateCredentialRequestThreeBuilder {
        <CreateCredentialRequestThreeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCredentialRequestThreeBuilder {
    create_signing_key_credential_fields: Option<CreateSigningKeyCredential>,
    r#type: Option<CreateCredentialRequestThreeType>,
}

impl CreateCredentialRequestThreeBuilder {
    pub fn create_signing_key_credential_fields(mut self, value: CreateSigningKeyCredential) -> Self {
        self.create_signing_key_credential_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: CreateCredentialRequestThreeType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateCredentialRequestThree`].
    /// This method will fail if any of the following fields are not set:
    /// - [`create_signing_key_credential_fields`](CreateCredentialRequestThreeBuilder::create_signing_key_credential_fields)
    /// - [`r#type`](CreateCredentialRequestThreeBuilder::r#type)
    pub fn build(self) -> Result<CreateCredentialRequestThree, BuildError> {
        Ok(CreateCredentialRequestThree {
            create_signing_key_credential_fields: self.create_signing_key_credential_fields.ok_or_else(|| BuildError::missing_field("create_signing_key_credential_fields"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
