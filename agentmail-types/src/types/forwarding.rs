pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct Forwarding {
    /// Addresses this level forwards to. `null` when the level sets nothing and uses the forwarding
    /// of the level above. An empty list means forwarding is turned off at this level, even when a
    /// level above forwards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destinations: Option<Vec<ForwardingDestination>>,
    /// Addresses in `destinations` that receive nothing yet because they are not verified, or because
    /// the address now reaches a different AgentMail inbox than the one it was verified for. Verify
    /// them with Start Verification and Confirm Verification. Empty when `destinations` is `null`.
    #[serde(default)]
    pub unverified: Vec<ForwardingDestination>,
}

impl Forwarding {
    pub fn builder() -> ForwardingBuilder {
        <ForwardingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ForwardingBuilder {
    destinations: Option<Vec<ForwardingDestination>>,
    unverified: Option<Vec<ForwardingDestination>>,
}

impl ForwardingBuilder {
    pub fn destinations(mut self, value: Vec<ForwardingDestination>) -> Self {
        self.destinations = Some(value);
        self
    }

    pub fn unverified(mut self, value: Vec<ForwardingDestination>) -> Self {
        self.unverified = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Forwarding`].
    /// This method will fail if any of the following fields are not set:
    /// - [`unverified`](ForwardingBuilder::unverified)
    pub fn build(self) -> Result<Forwarding, BuildError> {
        Ok(Forwarding {
            destinations: self.destinations,
            unverified: self.unverified.ok_or_else(|| BuildError::missing_field("unverified"))?,
        })
    }
}
