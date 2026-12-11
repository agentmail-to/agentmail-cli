pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum RetrieveCredentialResponseTwoType {
    #[serde(rename = "secret")]
    Secret,
}
impl fmt::Display for RetrieveCredentialResponseTwoType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Secret => "secret",
        };
        write!(f, "{}", s)
    }
}
