pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AssertCredentialResponse {
    #[serde(default)]
    pub credential_id: CredentialId,
    pub assertion: AuthenticationResponse,
}

impl AssertCredentialResponse {
    pub fn builder() -> AssertCredentialResponseBuilder {
        <AssertCredentialResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AssertCredentialResponseBuilder {
    credential_id: Option<CredentialId>,
    assertion: Option<AuthenticationResponse>,
}

impl AssertCredentialResponseBuilder {
    pub fn credential_id(mut self, value: CredentialId) -> Self {
        self.credential_id = Some(value);
        self
    }

    pub fn assertion(mut self, value: AuthenticationResponse) -> Self {
        self.assertion = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AssertCredentialResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`credential_id`](AssertCredentialResponseBuilder::credential_id)
    /// - [`assertion`](AssertCredentialResponseBuilder::assertion)
    pub fn build(self) -> Result<AssertCredentialResponse, BuildError> {
        Ok(AssertCredentialResponse {
            credential_id: self.credential_id.ok_or_else(|| BuildError::missing_field("credential_id"))?,
            assertion: self.assertion.ok_or_else(|| BuildError::missing_field("assertion"))?,
        })
    }
}
