pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PublicKeyCredentialRpEntity {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl PublicKeyCredentialRpEntity {
    pub fn builder() -> PublicKeyCredentialRpEntityBuilder {
        <PublicKeyCredentialRpEntityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PublicKeyCredentialRpEntityBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl PublicKeyCredentialRpEntityBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PublicKeyCredentialRpEntity`].
    pub fn build(self) -> Result<PublicKeyCredentialRpEntity, BuildError> {
        Ok(PublicKeyCredentialRpEntity {
            id: self.id,
            name: self.name,
        })
    }
}
