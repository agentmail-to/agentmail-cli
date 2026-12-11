pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum RetrieveCredentialResponseZeroType {
    #[serde(rename = "password")]
    Password,
}
impl fmt::Display for RetrieveCredentialResponseZeroType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Password => "password",
        };
        write!(f, "{}", s)
    }
}
