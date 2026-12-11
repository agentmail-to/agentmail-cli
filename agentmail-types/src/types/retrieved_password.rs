pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RetrievedPassword {
    #[serde(default)]
    pub user: CredentialUser,
    #[serde(default)]
    pub password: String,
}

impl RetrievedPassword {
    pub fn builder() -> RetrievedPasswordBuilder {
        <RetrievedPasswordBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrievedPasswordBuilder {
    user: Option<CredentialUser>,
    password: Option<String>,
}

impl RetrievedPasswordBuilder {
    pub fn user(mut self, value: CredentialUser) -> Self {
        self.user = Some(value);
        self
    }

    pub fn password(mut self, value: impl Into<String>) -> Self {
        self.password = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`RetrievedPassword`].
    /// This method will fail if any of the following fields are not set:
    /// - [`user`](RetrievedPasswordBuilder::user)
    /// - [`password`](RetrievedPasswordBuilder::password)
    pub fn build(self) -> Result<RetrievedPassword, BuildError> {
        Ok(RetrievedPassword {
            user: self.user.ok_or_else(|| BuildError::missing_field("user"))?,
            password: self.password.ok_or_else(|| BuildError::missing_field("password"))?,
        })
    }
}
