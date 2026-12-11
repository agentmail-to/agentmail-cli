pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateCredentialTotp {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuer: Option<String>,
}

impl UpdateCredentialTotp {
    pub fn builder() -> UpdateCredentialTotpBuilder {
        <UpdateCredentialTotpBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateCredentialTotpBuilder {
    issuer: Option<String>,
}

impl UpdateCredentialTotpBuilder {
    pub fn issuer(mut self, value: impl Into<String>) -> Self {
        self.issuer = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateCredentialTotp`].
    pub fn build(self) -> Result<UpdateCredentialTotp, BuildError> {
        Ok(UpdateCredentialTotp {
            issuer: self.issuer,
        })
    }
}
