pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum RotateCredentialRequest {
        RotateCredentialRequestZero(RotateCredentialRequestZero),

        RotateCredentialRequestOne(RotateCredentialRequestOne),

        RotateCredentialRequestTwo(RotateCredentialRequestTwo),

        RotateCredentialRequestThree(RotateCredentialRequestThree),

        RotateCredentialRequestFour(RotateCredentialRequestFour),
}

impl RotateCredentialRequest {
    pub fn is_rotate_credential_request_zero(&self) -> bool {
        matches!(self, Self::RotateCredentialRequestZero(_))
    }

    pub fn is_rotate_credential_request_one(&self) -> bool {
        matches!(self, Self::RotateCredentialRequestOne(_))
    }

    pub fn is_rotate_credential_request_two(&self) -> bool {
        matches!(self, Self::RotateCredentialRequestTwo(_))
    }

    pub fn is_rotate_credential_request_three(&self) -> bool {
        matches!(self, Self::RotateCredentialRequestThree(_))
    }

    pub fn is_rotate_credential_request_four(&self) -> bool {
        matches!(self, Self::RotateCredentialRequestFour(_))
    }


    pub fn as_rotate_credential_request_zero(&self) -> Option<&RotateCredentialRequestZero> {
        match self {
                    Self::RotateCredentialRequestZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_rotate_credential_request_zero(self) -> Option<RotateCredentialRequestZero> {
        match self {
                    Self::RotateCredentialRequestZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_rotate_credential_request_one(&self) -> Option<&RotateCredentialRequestOne> {
        match self {
                    Self::RotateCredentialRequestOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_rotate_credential_request_one(self) -> Option<RotateCredentialRequestOne> {
        match self {
                    Self::RotateCredentialRequestOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_rotate_credential_request_two(&self) -> Option<&RotateCredentialRequestTwo> {
        match self {
                    Self::RotateCredentialRequestTwo(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_rotate_credential_request_two(self) -> Option<RotateCredentialRequestTwo> {
        match self {
                    Self::RotateCredentialRequestTwo(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_rotate_credential_request_three(&self) -> Option<&RotateCredentialRequestThree> {
        match self {
                    Self::RotateCredentialRequestThree(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_rotate_credential_request_three(self) -> Option<RotateCredentialRequestThree> {
        match self {
                    Self::RotateCredentialRequestThree(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_rotate_credential_request_four(&self) -> Option<&RotateCredentialRequestFour> {
        match self {
                    Self::RotateCredentialRequestFour(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_rotate_credential_request_four(self) -> Option<RotateCredentialRequestFour> {
        match self {
                    Self::RotateCredentialRequestFour(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for RotateCredentialRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RotateCredentialRequestZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::RotateCredentialRequestOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::RotateCredentialRequestTwo(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::RotateCredentialRequestThree(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::RotateCredentialRequestFour(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
