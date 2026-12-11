pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum RotateCredentialRequestThreeType {
    #[serde(rename = "signing_key")]
    SigningKey,
}
impl fmt::Display for RotateCredentialRequestThreeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SigningKey => "signing_key",
        };
        write!(f, "{}", s)
    }
}
