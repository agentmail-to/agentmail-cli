pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ForwardingVerificationConfirmed {
    /// Time at which the address was verified.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub verified_at: DateTime<FixedOffset>,
}

impl ForwardingVerificationConfirmed {
    pub fn builder() -> ForwardingVerificationConfirmedBuilder {
        <ForwardingVerificationConfirmedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ForwardingVerificationConfirmedBuilder {
    verified_at: Option<DateTime<FixedOffset>>,
}

impl ForwardingVerificationConfirmedBuilder {
    pub fn verified_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.verified_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ForwardingVerificationConfirmed`].
    /// This method will fail if any of the following fields are not set:
    /// - [`verified_at`](ForwardingVerificationConfirmedBuilder::verified_at)
    pub fn build(self) -> Result<ForwardingVerificationConfirmed, BuildError> {
        Ok(ForwardingVerificationConfirmed {
            verified_at: self.verified_at.ok_or_else(|| BuildError::missing_field("verified_at"))?,
        })
    }
}
