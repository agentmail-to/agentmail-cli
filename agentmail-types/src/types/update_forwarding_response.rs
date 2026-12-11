pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateForwardingResponse {
    /// The list now set on this level. It does not say which addresses are verified; Get Forwarding
    /// does.
    #[serde(default)]
    pub destinations: Vec<ForwardingDestination>,
}

impl UpdateForwardingResponse {
    pub fn builder() -> UpdateForwardingResponseBuilder {
        <UpdateForwardingResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateForwardingResponseBuilder {
    destinations: Option<Vec<ForwardingDestination>>,
}

impl UpdateForwardingResponseBuilder {
    pub fn destinations(mut self, value: Vec<ForwardingDestination>) -> Self {
        self.destinations = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateForwardingResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`destinations`](UpdateForwardingResponseBuilder::destinations)
    pub fn build(self) -> Result<UpdateForwardingResponse, BuildError> {
        Ok(UpdateForwardingResponse {
            destinations: self.destinations.ok_or_else(|| BuildError::missing_field("destinations"))?,
        })
    }
}
