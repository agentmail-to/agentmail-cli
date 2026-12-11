pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RotateCredentialRequestTwo {
    #[serde(flatten)]
    pub rotate_secret_credential_fields: RotateSecretCredential,
    pub r#type: RotateCredentialRequestTwoType,
}

impl RotateCredentialRequestTwo {
    pub fn builder() -> RotateCredentialRequestTwoBuilder {
        <RotateCredentialRequestTwoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RotateCredentialRequestTwoBuilder {
    rotate_secret_credential_fields: Option<RotateSecretCredential>,
    r#type: Option<RotateCredentialRequestTwoType>,
}

impl RotateCredentialRequestTwoBuilder {
    pub fn rotate_secret_credential_fields(mut self, value: RotateSecretCredential) -> Self {
        self.rotate_secret_credential_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: RotateCredentialRequestTwoType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RotateCredentialRequestTwo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rotate_secret_credential_fields`](RotateCredentialRequestTwoBuilder::rotate_secret_credential_fields)
    /// - [`r#type`](RotateCredentialRequestTwoBuilder::r#type)
    pub fn build(self) -> Result<RotateCredentialRequestTwo, BuildError> {
        Ok(RotateCredentialRequestTwo {
            rotate_secret_credential_fields: self.rotate_secret_credential_fields.ok_or_else(|| BuildError::missing_field("rotate_secret_credential_fields"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
