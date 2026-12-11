pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RotateCredentialRequestFour {
    #[serde(flatten)]
    pub rotate_api_key_credential_fields: RotateApiKeyCredential,
    pub r#type: RotateCredentialRequestFourType,
}

impl RotateCredentialRequestFour {
    pub fn builder() -> RotateCredentialRequestFourBuilder {
        <RotateCredentialRequestFourBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RotateCredentialRequestFourBuilder {
    rotate_api_key_credential_fields: Option<RotateApiKeyCredential>,
    r#type: Option<RotateCredentialRequestFourType>,
}

impl RotateCredentialRequestFourBuilder {
    pub fn rotate_api_key_credential_fields(mut self, value: RotateApiKeyCredential) -> Self {
        self.rotate_api_key_credential_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: RotateCredentialRequestFourType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RotateCredentialRequestFour`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rotate_api_key_credential_fields`](RotateCredentialRequestFourBuilder::rotate_api_key_credential_fields)
    /// - [`r#type`](RotateCredentialRequestFourBuilder::r#type)
    pub fn build(self) -> Result<RotateCredentialRequestFour, BuildError> {
        Ok(RotateCredentialRequestFour {
            rotate_api_key_credential_fields: self.rotate_api_key_credential_fields.ok_or_else(|| BuildError::missing_field("rotate_api_key_credential_fields"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
