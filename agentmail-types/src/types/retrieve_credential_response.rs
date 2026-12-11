pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum RetrieveCredentialResponse {
        RetrieveCredentialResponseZero(RetrieveCredentialResponseZero),

        RetrieveCredentialResponseOne(RetrieveCredentialResponseOne),

        RetrieveCredentialResponseTwo(RetrieveCredentialResponseTwo),
}

impl RetrieveCredentialResponse {
    pub fn is_retrieve_credential_response_zero(&self) -> bool {
        matches!(self, Self::RetrieveCredentialResponseZero(_))
    }

    pub fn is_retrieve_credential_response_one(&self) -> bool {
        matches!(self, Self::RetrieveCredentialResponseOne(_))
    }

    pub fn is_retrieve_credential_response_two(&self) -> bool {
        matches!(self, Self::RetrieveCredentialResponseTwo(_))
    }


    pub fn as_retrieve_credential_response_zero(&self) -> Option<&RetrieveCredentialResponseZero> {
        match self {
                    Self::RetrieveCredentialResponseZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_retrieve_credential_response_zero(self) -> Option<RetrieveCredentialResponseZero> {
        match self {
                    Self::RetrieveCredentialResponseZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_retrieve_credential_response_one(&self) -> Option<&RetrieveCredentialResponseOne> {
        match self {
                    Self::RetrieveCredentialResponseOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_retrieve_credential_response_one(self) -> Option<RetrieveCredentialResponseOne> {
        match self {
                    Self::RetrieveCredentialResponseOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_retrieve_credential_response_two(&self) -> Option<&RetrieveCredentialResponseTwo> {
        match self {
                    Self::RetrieveCredentialResponseTwo(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_retrieve_credential_response_two(self) -> Option<RetrieveCredentialResponseTwo> {
        match self {
                    Self::RetrieveCredentialResponseTwo(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for RetrieveCredentialResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RetrieveCredentialResponseZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::RetrieveCredentialResponseOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::RetrieveCredentialResponseTwo(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
