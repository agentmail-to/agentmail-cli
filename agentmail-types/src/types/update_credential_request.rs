pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateCredentialRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<CredentialName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<UpdateCredentialUser>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rp: Option<UpdateCredentialRp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub totp: Option<UpdateCredentialTotp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<CredentialExpiresAt>,
}

impl UpdateCredentialRequest {
    pub fn builder() -> UpdateCredentialRequestBuilder {
        <UpdateCredentialRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateCredentialRequestBuilder {
    name: Option<CredentialName>,
    user: Option<UpdateCredentialUser>,
    rp: Option<UpdateCredentialRp>,
    totp: Option<UpdateCredentialTotp>,
    expires_at: Option<CredentialExpiresAt>,
}

impl UpdateCredentialRequestBuilder {
    pub fn name(mut self, value: CredentialName) -> Self {
        self.name = Some(value);
        self
    }

    pub fn user(mut self, value: UpdateCredentialUser) -> Self {
        self.user = Some(value);
        self
    }

    pub fn rp(mut self, value: UpdateCredentialRp) -> Self {
        self.rp = Some(value);
        self
    }

    pub fn totp(mut self, value: UpdateCredentialTotp) -> Self {
        self.totp = Some(value);
        self
    }

    pub fn expires_at(mut self, value: CredentialExpiresAt) -> Self {
        self.expires_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateCredentialRequest`].
    pub fn build(self) -> Result<UpdateCredentialRequest, BuildError> {
        Ok(UpdateCredentialRequest {
            name: self.name,
            user: self.user,
            rp: self.rp,
            totp: self.totp,
            expires_at: self.expires_at,
        })
    }
}
