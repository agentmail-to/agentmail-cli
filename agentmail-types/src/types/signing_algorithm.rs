pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SigningAlgorithm {
    EcdsaSha256,
    Ed25519,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SigningAlgorithm {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::EcdsaSha256 => serializer.serialize_str("ECDSA_SHA_256"),
            Self::Ed25519 => serializer.serialize_str("ED25519"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SigningAlgorithm {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "ECDSA_SHA_256" => Ok(Self::EcdsaSha256),
            "ED25519" => Ok(Self::Ed25519),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SigningAlgorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EcdsaSha256 => write!(f, "ECDSA_SHA_256"),
            Self::Ed25519 => write!(f, "ED25519"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
