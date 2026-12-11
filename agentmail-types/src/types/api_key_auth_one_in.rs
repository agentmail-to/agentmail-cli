pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ApiKeyAuthOneIn {
    #[serde(rename = "query")]
    Query,
}
impl fmt::Display for ApiKeyAuthOneIn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Query => "query",
        };
        write!(f, "{}", s)
    }
}
