pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Whether the inbox sends and receives mail. `deactivated` stops both:
/// sends return `403` with code `inbox_deactivated`, and incoming mail is
/// not delivered and not bounced, then or on reactivation. Mail already in
/// the inbox, its drafts, and its API keys are kept. Set `active` to
/// reactivate. `inactive` stops nothing: AgentMail sets it on an inbox that
/// has not sent or received mail in 30 days, and the inbox's next send or
/// receive makes it active again.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum InboxesInboxStatus {
    Active,
    Inactive,
    Deactivated,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for InboxesInboxStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Active => serializer.serialize_str("active"),
            Self::Inactive => serializer.serialize_str("inactive"),
            Self::Deactivated => serializer.serialize_str("deactivated"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for InboxesInboxStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "active" => Ok(Self::Active),
            "inactive" => Ok(Self::Inactive),
            "deactivated" => Ok(Self::Deactivated),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for InboxesInboxStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Active => write!(f, "active"),
            Self::Inactive => write!(f, "inactive"),
            Self::Deactivated => write!(f, "deactivated"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
