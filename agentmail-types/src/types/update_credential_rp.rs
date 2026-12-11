pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateCredentialRp {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl UpdateCredentialRp {
    pub fn builder() -> UpdateCredentialRpBuilder {
        <UpdateCredentialRpBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateCredentialRpBuilder {
    name: Option<String>,
}

impl UpdateCredentialRpBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateCredentialRp`].
    pub fn build(self) -> Result<UpdateCredentialRp, BuildError> {
        Ok(UpdateCredentialRp {
            name: self.name,
        })
    }
}
