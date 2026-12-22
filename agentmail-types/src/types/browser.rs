pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Browser {
    #[serde(flatten)]
    pub browser_item_fields: BrowserItem,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cdp_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extension_url: Option<String>,
}

impl Browser {
    pub fn builder() -> BrowserBuilder {
        <BrowserBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BrowserBuilder {
    browser_item_fields: Option<BrowserItem>,
    cdp_url: Option<String>,
    live_url: Option<String>,
    extension_url: Option<String>,
}

impl BrowserBuilder {
    pub fn browser_item_fields(mut self, value: BrowserItem) -> Self {
        self.browser_item_fields = Some(value);
        self
    }

    pub fn cdp_url(mut self, value: impl Into<String>) -> Self {
        self.cdp_url = Some(value.into());
        self
    }

    pub fn live_url(mut self, value: impl Into<String>) -> Self {
        self.live_url = Some(value.into());
        self
    }

    pub fn extension_url(mut self, value: impl Into<String>) -> Self {
        self.extension_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Browser`].
    /// This method will fail if any of the following fields are not set:
    /// - [`browser_item_fields`](BrowserBuilder::browser_item_fields)
    pub fn build(self) -> Result<Browser, BuildError> {
        Ok(Browser {
            browser_item_fields: self.browser_item_fields.ok_or_else(|| BuildError::missing_field("browser_item_fields"))?,
            cdp_url: self.cdp_url,
            live_url: self.live_url,
            extension_url: self.extension_url,
        })
    }
}
