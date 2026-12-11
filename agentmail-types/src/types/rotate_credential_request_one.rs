pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RotateCredentialRequestOne {
    #[serde(flatten)]
    pub rotate_totp_credential_fields: RotateTotpCredential,
    pub r#type: RotateCredentialRequestOneType,
}

impl RotateCredentialRequestOne {
    pub fn builder() -> RotateCredentialRequestOneBuilder {
        <RotateCredentialRequestOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RotateCredentialRequestOneBuilder {
    rotate_totp_credential_fields: Option<RotateTotpCredential>,
    r#type: Option<RotateCredentialRequestOneType>,
}

impl RotateCredentialRequestOneBuilder {
    pub fn rotate_totp_credential_fields(mut self, value: RotateTotpCredential) -> Self {
        self.rotate_totp_credential_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: RotateCredentialRequestOneType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RotateCredentialRequestOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`rotate_totp_credential_fields`](RotateCredentialRequestOneBuilder::rotate_totp_credential_fields)
    /// - [`r#type`](RotateCredentialRequestOneBuilder::r#type)
    pub fn build(self) -> Result<RotateCredentialRequestOne, BuildError> {
        Ok(RotateCredentialRequestOne {
            rotate_totp_credential_fields: self.rotate_totp_credential_fields.ok_or_else(|| BuildError::missing_field("rotate_totp_credential_fields"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
