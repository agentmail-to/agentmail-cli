pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ConfirmForwardingVerificationRequest {
    /// Address the code was sent to.
    #[serde(default)]
    pub destination: ForwardingDestination,
    /// The 10-character code from the email, shown as `XXXXX-XXXXX`. Case, spaces and the dash are
    /// ignored.
    #[serde(default)]
    pub code: String,
}

impl ConfirmForwardingVerificationRequest {
    pub fn builder() -> ConfirmForwardingVerificationRequestBuilder {
        <ConfirmForwardingVerificationRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConfirmForwardingVerificationRequestBuilder {
    destination: Option<ForwardingDestination>,
    code: Option<String>,
}

impl ConfirmForwardingVerificationRequestBuilder {
    pub fn destination(mut self, value: ForwardingDestination) -> Self {
        self.destination = Some(value);
        self
    }

    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ConfirmForwardingVerificationRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`destination`](ConfirmForwardingVerificationRequestBuilder::destination)
    /// - [`code`](ConfirmForwardingVerificationRequestBuilder::code)
    pub fn build(self) -> Result<ConfirmForwardingVerificationRequest, BuildError> {
        Ok(ConfirmForwardingVerificationRequest {
            destination: self.destination.ok_or_else(|| BuildError::missing_field("destination"))?,
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
        })
    }
}

