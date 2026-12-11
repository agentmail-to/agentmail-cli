pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PublicKeyCredentialParameters {
    #[serde(default)]
    pub r#type: String,
    #[serde(default)]
    pub alg: i64,
}

impl PublicKeyCredentialParameters {
    pub fn builder() -> PublicKeyCredentialParametersBuilder {
        <PublicKeyCredentialParametersBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PublicKeyCredentialParametersBuilder {
    r#type: Option<String>,
    alg: Option<i64>,
}

impl PublicKeyCredentialParametersBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn alg(mut self, value: i64) -> Self {
        self.alg = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PublicKeyCredentialParameters`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](PublicKeyCredentialParametersBuilder::r#type)
    /// - [`alg`](PublicKeyCredentialParametersBuilder::alg)
    pub fn build(self) -> Result<PublicKeyCredentialParameters, BuildError> {
        Ok(PublicKeyCredentialParameters {
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
            alg: self.alg.ok_or_else(|| BuildError::missing_field("alg"))?,
        })
    }
}
