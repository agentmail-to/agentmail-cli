pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SmartLabelInput {
    #[serde(default)]
    pub name: SmartLabelName,
    /// The yes/no question asked about each email this level receives, in plain language, for
    /// example "Is this an invoice or a receipt?". 1 to 1000 characters.
    #[serde(default)]
    pub description: String,
    /// How sure the answer must be to add the label: a match is a score at or over this value.
    /// Greater than 0 and less than 1. Defaults to 0.7.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold: Option<f64>,
}

impl SmartLabelInput {
    pub fn builder() -> SmartLabelInputBuilder {
        <SmartLabelInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SmartLabelInputBuilder {
    name: Option<SmartLabelName>,
    description: Option<String>,
    threshold: Option<f64>,
}

impl SmartLabelInputBuilder {
    pub fn name(mut self, value: SmartLabelName) -> Self {
        self.name = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn threshold(mut self, value: f64) -> Self {
        self.threshold = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SmartLabelInput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](SmartLabelInputBuilder::name)
    /// - [`description`](SmartLabelInputBuilder::description)
    pub fn build(self) -> Result<SmartLabelInput, BuildError> {
        Ok(SmartLabelInput {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            description: self.description.ok_or_else(|| BuildError::missing_field("description"))?,
            threshold: self.threshold,
        })
    }
}
