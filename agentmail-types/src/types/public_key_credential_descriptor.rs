pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PublicKeyCredentialDescriptor {
    #[serde(default)]
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transports: Option<Vec<String>>,
}

impl PublicKeyCredentialDescriptor {
    pub fn builder() -> PublicKeyCredentialDescriptorBuilder {
        <PublicKeyCredentialDescriptorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PublicKeyCredentialDescriptorBuilder {
    id: Option<String>,
    r#type: Option<String>,
    transports: Option<Vec<String>>,
}

impl PublicKeyCredentialDescriptorBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn transports(mut self, value: Vec<String>) -> Self {
        self.transports = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PublicKeyCredentialDescriptor`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](PublicKeyCredentialDescriptorBuilder::id)
    pub fn build(self) -> Result<PublicKeyCredentialDescriptor, BuildError> {
        Ok(PublicKeyCredentialDescriptor {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            r#type: self.r#type,
            transports: self.transports,
        })
    }
}
