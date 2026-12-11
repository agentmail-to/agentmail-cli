pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ForwardingVerificationStarted {
    /// Time at which the emailed code stops working, 24 hours after it was sent.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub expires_at: DateTime<FixedOffset>,
}

impl ForwardingVerificationStarted {
    pub fn builder() -> ForwardingVerificationStartedBuilder {
        <ForwardingVerificationStartedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ForwardingVerificationStartedBuilder {
    expires_at: Option<DateTime<FixedOffset>>,
}

impl ForwardingVerificationStartedBuilder {
    pub fn expires_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.expires_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ForwardingVerificationStarted`].
    /// This method will fail if any of the following fields are not set:
    /// - [`expires_at`](ForwardingVerificationStartedBuilder::expires_at)
    pub fn build(self) -> Result<ForwardingVerificationStarted, BuildError> {
        Ok(ForwardingVerificationStarted {
            expires_at: self.expires_at.ok_or_else(|| BuildError::missing_field("expires_at"))?,
        })
    }
}
