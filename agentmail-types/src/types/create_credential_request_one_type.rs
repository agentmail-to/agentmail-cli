pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CreateCredentialRequestOneType {
    #[serde(rename = "totp")]
    Totp,
}
impl fmt::Display for CreateCredentialRequestOneType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Totp => "totp",
        };
        write!(f, "{}", s)
    }
}
