pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PasswordUser {
    #[serde(default)]
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

impl PasswordUser {
    pub fn builder() -> PasswordUserBuilder {
        <PasswordUserBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PasswordUserBuilder {
    name: Option<String>,
    display_name: Option<String>,
}

impl PasswordUserBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PasswordUser`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](PasswordUserBuilder::name)
    pub fn build(self) -> Result<PasswordUser, BuildError> {
        Ok(PasswordUser {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            display_name: self.display_name,
        })
    }
}
