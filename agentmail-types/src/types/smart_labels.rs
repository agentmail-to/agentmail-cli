pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SmartLabels {
    /// The level these smart labels belong to.
    pub scope: SmartLabelScope,
    /// The smart labels this level defines. Empty when it defines none.
    #[serde(default)]
    pub smart_labels: Vec<SmartLabel>,
    /// On Get Smart Labels for a pod or an inbox only: the smart labels it inherits from the levels
    /// above, narrowest level first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inherited: Option<Vec<InheritedSmartLabel>>,
    /// On Get only: time at which this level's smart labels were first saved. Absent when it has never
    /// saved any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<FixedOffset>>,
    /// On Get and Update: time at which this level's smart labels were last saved. Absent on Get when
    /// it has never saved any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime<FixedOffset>>,
}

impl SmartLabels {
    pub fn builder() -> SmartLabelsBuilder {
        <SmartLabelsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SmartLabelsBuilder {
    scope: Option<SmartLabelScope>,
    smart_labels: Option<Vec<SmartLabel>>,
    inherited: Option<Vec<InheritedSmartLabel>>,
    created_at: Option<DateTime<FixedOffset>>,
    updated_at: Option<DateTime<FixedOffset>>,
}

impl SmartLabelsBuilder {
    pub fn scope(mut self, value: SmartLabelScope) -> Self {
        self.scope = Some(value);
        self
    }

    pub fn smart_labels(mut self, value: Vec<SmartLabel>) -> Self {
        self.smart_labels = Some(value);
        self
    }

    pub fn inherited(mut self, value: Vec<InheritedSmartLabel>) -> Self {
        self.inherited = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SmartLabels`].
    /// This method will fail if any of the following fields are not set:
    /// - [`scope`](SmartLabelsBuilder::scope)
    /// - [`smart_labels`](SmartLabelsBuilder::smart_labels)
    pub fn build(self) -> Result<SmartLabels, BuildError> {
        Ok(SmartLabels {
            scope: self.scope.ok_or_else(|| BuildError::missing_field("scope"))?,
            smart_labels: self.smart_labels.ok_or_else(|| BuildError::missing_field("smart_labels"))?,
            inherited: self.inherited,
            created_at: self.created_at,
            updated_at: self.updated_at,
        })
    }
}
