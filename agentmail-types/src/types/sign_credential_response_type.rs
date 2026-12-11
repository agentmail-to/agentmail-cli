pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum SignCredentialResponseType {
    #[serde(rename = "signing_key")]
    SigningKey,
}
impl fmt::Display for SignCredentialResponseType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SigningKey => "signing_key",
        };
        write!(f, "{}", s)
    }
}
