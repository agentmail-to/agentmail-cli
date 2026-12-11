pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SmartLabel {
    #[serde(default)]
    pub name: SmartLabelName,
    /// The yes/no question asked about each email this level receives, in plain language, for
    /// example "Is this an invoice or a receipt?". 1 to 1000 characters.
    #[serde(default)]
    pub description: String,
    /// How sure the answer must be to add the label: a match is a score at or over this value.
    /// Greater than 0 and less than 1. Defaults to 0.7 when left out.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub threshold: f64,
}

impl SmartLabel {
    pub fn builder() -> SmartLabelBuilder {
        <SmartLabelBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SmartLabelBuilder {
    name: Option<SmartLabelName>,
    description: Option<String>,
    threshold: Option<f64>,
}

impl SmartLabelBuilder {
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

    /// Consumes the builder and constructs a [`SmartLabel`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](SmartLabelBuilder::name)
    /// - [`description`](SmartLabelBuilder::description)
    /// - [`threshold`](SmartLabelBuilder::threshold)
    pub fn build(self) -> Result<SmartLabel, BuildError> {
        Ok(SmartLabel {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            description: self.description.ok_or_else(|| BuildError::missing_field("description"))?,
            threshold: self.threshold.ok_or_else(|| BuildError::missing_field("threshold"))?,
        })
    }
}
