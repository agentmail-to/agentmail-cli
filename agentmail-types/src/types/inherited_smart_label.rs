pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InheritedSmartLabel {
    #[serde(flatten)]
    pub smart_label_fields: SmartLabel,
    /// The level that defines this smart label.
    pub scope: SmartLabelScope,
    /// `true` when a narrower level (this one, or the pod between it and the organization) defines
    /// the same name, so that definition is used instead of this one.
    #[serde(default)]
    pub overridden: bool,
}

impl InheritedSmartLabel {
    pub fn builder() -> InheritedSmartLabelBuilder {
        <InheritedSmartLabelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InheritedSmartLabelBuilder {
    smart_label_fields: Option<SmartLabel>,
    scope: Option<SmartLabelScope>,
    overridden: Option<bool>,
}

impl InheritedSmartLabelBuilder {
    pub fn smart_label_fields(mut self, value: SmartLabel) -> Self {
        self.smart_label_fields = Some(value);
        self
    }

    pub fn scope(mut self, value: SmartLabelScope) -> Self {
        self.scope = Some(value);
        self
    }

    pub fn overridden(mut self, value: bool) -> Self {
        self.overridden = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InheritedSmartLabel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`smart_label_fields`](InheritedSmartLabelBuilder::smart_label_fields)
    /// - [`scope`](InheritedSmartLabelBuilder::scope)
    /// - [`overridden`](InheritedSmartLabelBuilder::overridden)
    pub fn build(self) -> Result<InheritedSmartLabel, BuildError> {
        Ok(InheritedSmartLabel {
            smart_label_fields: self.smart_label_fields.ok_or_else(|| BuildError::missing_field("smart_label_fields"))?,
            scope: self.scope.ok_or_else(|| BuildError::missing_field("scope"))?,
            overridden: self.overridden.ok_or_else(|| BuildError::missing_field("overridden"))?,
        })
    }
}
