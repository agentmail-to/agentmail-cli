pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateCredentialUser {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

impl UpdateCredentialUser {
    pub fn builder() -> UpdateCredentialUserBuilder {
        <UpdateCredentialUserBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateCredentialUserBuilder {
    name: Option<String>,
    display_name: Option<String>,
}

impl UpdateCredentialUserBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateCredentialUser`].
    pub fn build(self) -> Result<UpdateCredentialUser, BuildError> {
        Ok(UpdateCredentialUser {
            name: self.name,
            display_name: self.display_name,
        })
    }
}
