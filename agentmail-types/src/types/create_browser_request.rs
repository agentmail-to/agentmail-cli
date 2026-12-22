pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateBrowserRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_minutes: Option<BrowserDurationMinutes>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stealth: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy: Option<bool>,
}

impl CreateBrowserRequest {
    pub fn builder() -> CreateBrowserRequestBuilder {
        <CreateBrowserRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateBrowserRequestBuilder {
    duration_minutes: Option<BrowserDurationMinutes>,
    stealth: Option<bool>,
    proxy: Option<bool>,
}

impl CreateBrowserRequestBuilder {
    pub fn duration_minutes(mut self, value: BrowserDurationMinutes) -> Self {
        self.duration_minutes = Some(value);
        self
    }

    pub fn stealth(mut self, value: bool) -> Self {
        self.stealth = Some(value);
        self
    }

    pub fn proxy(mut self, value: bool) -> Self {
        self.proxy = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateBrowserRequest`].
    pub fn build(self) -> Result<CreateBrowserRequest, BuildError> {
        Ok(CreateBrowserRequest {
            duration_minutes: self.duration_minutes,
            stealth: self.stealth,
            proxy: self.proxy,
        })
    }
}
