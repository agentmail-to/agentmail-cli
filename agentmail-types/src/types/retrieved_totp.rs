pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RetrievedTotp {
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub expires_at: DateTime<FixedOffset>,
}

impl RetrievedTotp {
    pub fn builder() -> RetrievedTotpBuilder {
        <RetrievedTotpBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RetrievedTotpBuilder {
    code: Option<String>,
    expires_at: Option<DateTime<FixedOffset>>,
}

impl RetrievedTotpBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn expires_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.expires_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RetrievedTotp`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](RetrievedTotpBuilder::code)
    /// - [`expires_at`](RetrievedTotpBuilder::expires_at)
    pub fn build(self) -> Result<RetrievedTotp, BuildError> {
        Ok(RetrievedTotp {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            expires_at: self.expires_at.ok_or_else(|| BuildError::missing_field("expires_at"))?,
        })
    }
}
