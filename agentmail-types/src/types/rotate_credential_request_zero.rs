pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RotateCredentialRequestZero {
    #[serde(flatten)]
    pub rotate_password_credential_fields: RotatePasswordCredential,
    pub r#type: RotateCredentialRequestZeroType,
}

impl RotateCredentialRequestZero {
    pub fn builder() -> RotateCredentialRequestZeroBuilder {
        <RotateCredentialRequestZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RotateCredentialRequestZeroBuilder {
    rotate_password_credential_fields: Option<RotatePasswordCredential>,
    r#type: Option<RotateCredentialRequestZeroType>,
}

impl RotateCredentialRequestZeroBuilder {
    pub fn rotate_password_credential_fields(mut self, value: RotatePasswordCredential) -> Self {
        self.rotate_password_credential_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: RotateCredentialRequestZeroType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RotateCredentialRequestZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rotate_password_credential_fields`](RotateCredentialRequestZeroBuilder::rotate_password_credential_fields)
    /// - [`r#type`](RotateCredentialRequestZeroBuilder::r#type)
    pub fn build(self) -> Result<RotateCredentialRequestZero, BuildError> {
        Ok(RotateCredentialRequestZero {
            rotate_password_credential_fields: self.rotate_password_credential_fields.ok_or_else(|| BuildError::missing_field("rotate_password_credential_fields"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
