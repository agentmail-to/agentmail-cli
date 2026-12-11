pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum CreateCredentialRequest {
        CreateCredentialRequestZero(CreateCredentialRequestZero),

        CreateCredentialRequestOne(CreateCredentialRequestOne),

        CreateCredentialRequestTwo(CreateCredentialRequestTwo),

        CreateCredentialRequestThree(CreateCredentialRequestThree),

        CreateCredentialRequestFour(CreateCredentialRequestFour),
}

impl CreateCredentialRequest {
    pub fn is_create_credential_request_zero(&self) -> bool {
        matches!(self, Self::CreateCredentialRequestZero(_))
    }

    pub fn is_create_credential_request_one(&self) -> bool {
        matches!(self, Self::CreateCredentialRequestOne(_))
    }

    pub fn is_create_credential_request_two(&self) -> bool {
        matches!(self, Self::CreateCredentialRequestTwo(_))
    }

    pub fn is_create_credential_request_three(&self) -> bool {
        matches!(self, Self::CreateCredentialRequestThree(_))
    }

    pub fn is_create_credential_request_four(&self) -> bool {
        matches!(self, Self::CreateCredentialRequestFour(_))
    }


    pub fn as_create_credential_request_zero(&self) -> Option<&CreateCredentialRequestZero> {
        match self {
                    Self::CreateCredentialRequestZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_create_credential_request_zero(self) -> Option<CreateCredentialRequestZero> {
        match self {
                    Self::CreateCredentialRequestZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_create_credential_request_one(&self) -> Option<&CreateCredentialRequestOne> {
        match self {
                    Self::CreateCredentialRequestOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_create_credential_request_one(self) -> Option<CreateCredentialRequestOne> {
        match self {
                    Self::CreateCredentialRequestOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_create_credential_request_two(&self) -> Option<&CreateCredentialRequestTwo> {
        match self {
                    Self::CreateCredentialRequestTwo(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_create_credential_request_two(self) -> Option<CreateCredentialRequestTwo> {
        match self {
                    Self::CreateCredentialRequestTwo(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_create_credential_request_three(&self) -> Option<&CreateCredentialRequestThree> {
        match self {
                    Self::CreateCredentialRequestThree(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_create_credential_request_three(self) -> Option<CreateCredentialRequestThree> {
        match self {
                    Self::CreateCredentialRequestThree(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_create_credential_request_four(&self) -> Option<&CreateCredentialRequestFour> {
        match self {
                    Self::CreateCredentialRequestFour(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_create_credential_request_four(self) -> Option<CreateCredentialRequestFour> {
        match self {
                    Self::CreateCredentialRequestFour(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for CreateCredentialRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CreateCredentialRequestZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::CreateCredentialRequestOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::CreateCredentialRequestTwo(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::CreateCredentialRequestThree(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::CreateCredentialRequestFour(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
