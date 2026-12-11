pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum RegistrationResponseType {
    #[serde(rename = "public-key")]
    PublicKey,
}
impl fmt::Display for RegistrationResponseType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PublicKey => "public-key",
        };
        write!(f, "{}", s)
    }
}
