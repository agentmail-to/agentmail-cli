pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ApiKeyAuthZeroIn {
    #[serde(rename = "header")]
    Header,
}
impl fmt::Display for ApiKeyAuthZeroIn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Header => "header",
        };
        write!(f, "{}", s)
    }
}
