pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CredentialType {
    Password,
    Totp,
    Secret,
    SigningKey,
    Passkey,
    ApiKey,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CredentialType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Password => serializer.serialize_str("password"),
            Self::Totp => serializer.serialize_str("totp"),
            Self::Secret => serializer.serialize_str("secret"),
            Self::SigningKey => serializer.serialize_str("signing_key"),
            Self::Passkey => serializer.serialize_str("passkey"),
            Self::ApiKey => serializer.serialize_str("api_key"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CredentialType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "password" => Ok(Self::Password),
            "totp" => Ok(Self::Totp),
            "secret" => Ok(Self::Secret),
            "signing_key" => Ok(Self::SigningKey),
            "passkey" => Ok(Self::Passkey),
            "api_key" => Ok(Self::ApiKey),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CredentialType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Password => write!(f, "password"),
            Self::Totp => write!(f, "totp"),
            Self::Secret => write!(f, "secret"),
            Self::SigningKey => write!(f, "signing_key"),
            Self::Passkey => write!(f, "passkey"),
            Self::ApiKey => write!(f, "api_key"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
