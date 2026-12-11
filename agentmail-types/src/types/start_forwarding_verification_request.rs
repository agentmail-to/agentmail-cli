pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct StartForwardingVerificationRequest {
    /// Address to verify. AgentMail emails it a confirmation code.
    #[serde(default)]
    pub destination: ForwardingDestination,
}

impl StartForwardingVerificationRequest {
    pub fn builder() -> StartForwardingVerificationRequestBuilder {
        <StartForwardingVerificationRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StartForwardingVerificationRequestBuilder {
    destination: Option<ForwardingDestination>,
}

impl StartForwardingVerificationRequestBuilder {
    pub fn destination(mut self, value: ForwardingDestination) -> Self {
        self.destination = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StartForwardingVerificationRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`destination`](StartForwardingVerificationRequestBuilder::destination)
    pub fn build(self) -> Result<StartForwardingVerificationRequest, BuildError> {
        Ok(StartForwardingVerificationRequest {
            destination: self.destination.ok_or_else(|| BuildError::missing_field("destination"))?,
        })
    }
}

