pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RotateTotpCredential {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub otpauth_uri: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub totp: Option<TotpSettings>,
}

impl RotateTotpCredential {
    pub fn builder() -> RotateTotpCredentialBuilder {
        <RotateTotpCredentialBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RotateTotpCredentialBuilder {
    seed: Option<String>,
    otpauth_uri: Option<String>,
    totp: Option<TotpSettings>,
}

impl RotateTotpCredentialBuilder {
    pub fn seed(mut self, value: impl Into<String>) -> Self {
        self.seed = Some(value.into());
        self
    }

    pub fn otpauth_uri(mut self, value: impl Into<String>) -> Self {
        self.otpauth_uri = Some(value.into());
        self
    }

    pub fn totp(mut self, value: TotpSettings) -> Self {
        self.totp = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RotateTotpCredential`].
    pub fn build(self) -> Result<RotateTotpCredential, BuildError> {
        Ok(RotateTotpCredential {
            seed: self.seed,
            otpauth_uri: self.otpauth_uri,
            totp: self.totp,
        })
    }
}
