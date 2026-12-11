pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateForwardingRequest {
    /// The full list of addresses this level forwards to. It replaces the level's current list. At
    /// most 5, with no repeats. Send an empty list to turn forwarding off at this level, even when a
    /// level above forwards.
    #[serde(default)]
    pub destinations: Vec<ForwardingDestination>,
}

impl UpdateForwardingRequest {
    pub fn builder() -> UpdateForwardingRequestBuilder {
        <UpdateForwardingRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateForwardingRequestBuilder {
    destinations: Option<Vec<ForwardingDestination>>,
}

impl UpdateForwardingRequestBuilder {
    pub fn destinations(mut self, value: Vec<ForwardingDestination>) -> Self {
        self.destinations = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateForwardingRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`destinations`](UpdateForwardingRequestBuilder::destinations)
    pub fn build(self) -> Result<UpdateForwardingRequest, BuildError> {
        Ok(UpdateForwardingRequest {
            destinations: self.destinations.ok_or_else(|| BuildError::missing_field("destinations"))?,
        })
    }
}
