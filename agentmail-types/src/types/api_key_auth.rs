pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum ApiKeyAuth {
        ApiKeyAuthZero(ApiKeyAuthZero),

        ApiKeyAuthOne(ApiKeyAuthOne),
}

impl ApiKeyAuth {
    pub fn is_api_key_auth_zero(&self) -> bool {
        matches!(self, Self::ApiKeyAuthZero(_))
    }

    pub fn is_api_key_auth_one(&self) -> bool {
        matches!(self, Self::ApiKeyAuthOne(_))
    }


    pub fn as_api_key_auth_zero(&self) -> Option<&ApiKeyAuthZero> {
        match self {
                    Self::ApiKeyAuthZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_api_key_auth_zero(self) -> Option<ApiKeyAuthZero> {
        match self {
                    Self::ApiKeyAuthZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_api_key_auth_one(&self) -> Option<&ApiKeyAuthOne> {
        match self {
                    Self::ApiKeyAuthOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_api_key_auth_one(self) -> Option<ApiKeyAuthOne> {
        match self {
                    Self::ApiKeyAuthOne(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for ApiKeyAuth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ApiKeyAuthZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ApiKeyAuthOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
