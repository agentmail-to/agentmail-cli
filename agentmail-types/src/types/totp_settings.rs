pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TotpSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub algorithm: Option<TotpAlgorithm>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub digits: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuer: Option<String>,
}

impl TotpSettings {
    pub fn builder() -> TotpSettingsBuilder {
        <TotpSettingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TotpSettingsBuilder {
    algorithm: Option<TotpAlgorithm>,
    digits: Option<i64>,
    period: Option<i64>,
    issuer: Option<String>,
}

impl TotpSettingsBuilder {
    pub fn algorithm(mut self, value: TotpAlgorithm) -> Self {
        self.algorithm = Some(value);
        self
    }

    pub fn digits(mut self, value: i64) -> Self {
        self.digits = Some(value);
        self
    }

    pub fn period(mut self, value: i64) -> Self {
        self.period = Some(value);
        self
    }

    pub fn issuer(mut self, value: impl Into<String>) -> Self {
        self.issuer = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TotpSettings`].
    pub fn build(self) -> Result<TotpSettings, BuildError> {
        Ok(TotpSettings {
            algorithm: self.algorithm,
            digits: self.digits,
            period: self.period,
            issuer: self.issuer,
        })
    }
}
