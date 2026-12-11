pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RegisterPasskeyResponse {
    pub credential: Credential,
    pub registration: RegistrationResponse,
}

impl RegisterPasskeyResponse {
    pub fn builder() -> RegisterPasskeyResponseBuilder {
        <RegisterPasskeyResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RegisterPasskeyResponseBuilder {
    credential: Option<Credential>,
    registration: Option<RegistrationResponse>,
}

impl RegisterPasskeyResponseBuilder {
    pub fn credential(mut self, value: Credential) -> Self {
        self.credential = Some(value);
        self
    }

    pub fn registration(mut self, value: RegistrationResponse) -> Self {
        self.registration = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RegisterPasskeyResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`credential`](RegisterPasskeyResponseBuilder::credential)
    /// - [`registration`](RegisterPasskeyResponseBuilder::registration)
    pub fn build(self) -> Result<RegisterPasskeyResponse, BuildError> {
        Ok(RegisterPasskeyResponse {
            credential: self.credential.ok_or_else(|| BuildError::missing_field("credential"))?,
            registration: self.registration.ok_or_else(|| BuildError::missing_field("registration"))?,
        })
    }
}
