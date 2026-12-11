pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SmartLabelScore {
    /// Name of the smart label.
    #[serde(default)]
    pub smart_label: String,
    /// The level whose definition was asked, the narrowest level that defines the name.
    pub scope: SmartLabelScopeType,
    /// How likely the answer to the question is yes, from 0 to 1.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub score: f64,
    /// The smart label's threshold when it was asked. The label was added when `score` is at or over it.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub threshold: f64,
}

impl SmartLabelScore {
    pub fn builder() -> SmartLabelScoreBuilder {
        <SmartLabelScoreBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SmartLabelScoreBuilder {
    smart_label: Option<String>,
    scope: Option<SmartLabelScopeType>,
    score: Option<f64>,
    threshold: Option<f64>,
}

impl SmartLabelScoreBuilder {
    pub fn smart_label(mut self, value: impl Into<String>) -> Self {
        self.smart_label = Some(value.into());
        self
    }

    pub fn scope(mut self, value: SmartLabelScopeType) -> Self {
        self.scope = Some(value);
        self
    }

    pub fn score(mut self, value: f64) -> Self {
        self.score = Some(value);
        self
    }

    pub fn threshold(mut self, value: f64) -> Self {
        self.threshold = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SmartLabelScore`].
    /// This method will fail if any of the following fields are not set:
    /// - [`smart_label`](SmartLabelScoreBuilder::smart_label)
    /// - [`scope`](SmartLabelScoreBuilder::scope)
    /// - [`score`](SmartLabelScoreBuilder::score)
    /// - [`threshold`](SmartLabelScoreBuilder::threshold)
    pub fn build(self) -> Result<SmartLabelScore, BuildError> {
        Ok(SmartLabelScore {
            smart_label: self.smart_label.ok_or_else(|| BuildError::missing_field("smart_label"))?,
            scope: self.scope.ok_or_else(|| BuildError::missing_field("scope"))?,
            score: self.score.ok_or_else(|| BuildError::missing_field("score"))?,
            threshold: self.threshold.ok_or_else(|| BuildError::missing_field("threshold"))?,
        })
    }
}
