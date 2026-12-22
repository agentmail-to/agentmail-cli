pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum UpdateBrowserStatus {
    #[serde(rename = "stopped")]
    Stopped,
}
impl fmt::Display for UpdateBrowserStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Stopped => "stopped",
        };
        write!(f, "{}", s)
    }
}
