pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum RegistrationResponseAuthenticatorAttachment {
    #[serde(rename = "platform")]
    Platform,
}
impl fmt::Display for RegistrationResponseAuthenticatorAttachment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Platform => "platform",
        };
        write!(f, "{}", s)
    }
}
