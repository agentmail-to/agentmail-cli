pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SmartLabelScope {
    pub r#type: SmartLabelScopeType,
    /// ID of the organization or pod, or the inbox's address.
    #[serde(default)]
    pub id: String,
}

impl SmartLabelScope {
    pub fn builder() -> SmartLabelScopeBuilder {
        <SmartLabelScopeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SmartLabelScopeBuilder {
    r#type: Option<SmartLabelScopeType>,
    id: Option<String>,
}

impl SmartLabelScopeBuilder {
    pub fn r#type(mut self, value: SmartLabelScopeType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SmartLabelScope`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](SmartLabelScopeBuilder::r#type)
    /// - [`id`](SmartLabelScopeBuilder::id)
    pub fn build(self) -> Result<SmartLabelScope, BuildError> {
        Ok(SmartLabelScope {
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
