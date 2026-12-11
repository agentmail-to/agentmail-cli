pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateSmartLabelsRequest {
    /// The full set of smart labels for this level. It replaces the level's current set. At most 12,
    /// with no repeated names. Send an empty list to define none.
    #[serde(default)]
    pub smart_labels: Vec<SmartLabelInput>,
}

impl UpdateSmartLabelsRequest {
    pub fn builder() -> UpdateSmartLabelsRequestBuilder {
        <UpdateSmartLabelsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSmartLabelsRequestBuilder {
    smart_labels: Option<Vec<SmartLabelInput>>,
}

impl UpdateSmartLabelsRequestBuilder {
    pub fn smart_labels(mut self, value: Vec<SmartLabelInput>) -> Self {
        self.smart_labels = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSmartLabelsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`smart_labels`](UpdateSmartLabelsRequestBuilder::smart_labels)
    pub fn build(self) -> Result<UpdateSmartLabelsRequest, BuildError> {
        Ok(UpdateSmartLabelsRequest {
            smart_labels: self.smart_labels.ok_or_else(|| BuildError::missing_field("smart_labels"))?,
        })
    }
}
