pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AuditLogCreatedEventEventType {
    #[serde(rename = "audit_log.created")]
    AuditLogCreated,
}
impl fmt::Display for AuditLogCreatedEventEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::AuditLogCreated => "audit_log.created",
        };
        write!(f, "{}", s)
    }
}
