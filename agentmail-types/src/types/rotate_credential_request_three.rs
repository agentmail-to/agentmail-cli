pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RotateCredentialRequestThree {
    #[serde(flatten)]
    pub rotate_signing_key_credential_fields: RotateSigningKeyCredential,
    pub r#type: RotateCredentialRequestThreeType,
}

impl RotateCredentialRequestThree {
    pub fn builder() -> RotateCredentialRequestThreeBuilder {
        <RotateCredentialRequestThreeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RotateCredentialRequestThreeBuilder {
    rotate_signing_key_credential_fields: Option<RotateSigningKeyCredential>,
    r#type: Option<RotateCredentialRequestThreeType>,
}

impl RotateCredentialRequestThreeBuilder {
    pub fn rotate_signing_key_credential_fields(mut self, value: RotateSigningKeyCredential) -> Self {
        self.rotate_signing_key_credential_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: RotateCredentialRequestThreeType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RotateCredentialRequestThree`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rotate_signing_key_credential_fields`](RotateCredentialRequestThreeBuilder::rotate_signing_key_credential_fields)
    /// - [`r#type`](RotateCredentialRequestThreeBuilder::r#type)
    pub fn build(self) -> Result<RotateCredentialRequestThree, BuildError> {
        Ok(RotateCredentialRequestThree {
            rotate_signing_key_credential_fields: self.rotate_signing_key_credential_fields.ok_or_else(|| BuildError::missing_field("rotate_signing_key_credential_fields"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
