pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BrowserItem {
    #[serde(default)]
    pub browser_id: BrowserId,
    #[serde(default)]
    pub organization_id: OrganizationId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pod_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbox_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_id: Option<ApiKeyId>,
    pub status: BrowserStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stealth: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy: Option<bool>,
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub expires_at: DateTime<FixedOffset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stopped_at: Option<DateTime<FixedOffset>>,
}

impl BrowserItem {
    pub fn builder() -> BrowserItemBuilder {
        <BrowserItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BrowserItemBuilder {
    browser_id: Option<BrowserId>,
    organization_id: Option<OrganizationId>,
    pod_id: Option<String>,
    inbox_id: Option<String>,
    api_key_id: Option<ApiKeyId>,
    status: Option<BrowserStatus>,
    stealth: Option<bool>,
    proxy: Option<bool>,
    created_at: Option<DateTime<FixedOffset>>,
    expires_at: Option<DateTime<FixedOffset>>,
    stopped_at: Option<DateTime<FixedOffset>>,
}

impl BrowserItemBuilder {
    pub fn browser_id(mut self, value: BrowserId) -> Self {
        self.browser_id = Some(value);
        self
    }

    pub fn organization_id(mut self, value: OrganizationId) -> Self {
        self.organization_id = Some(value);
        self
    }

    pub fn pod_id(mut self, value: impl Into<String>) -> Self {
        self.pod_id = Some(value.into());
        self
    }

    pub fn inbox_id(mut self, value: impl Into<String>) -> Self {
        self.inbox_id = Some(value.into());
        self
    }

    pub fn api_key_id(mut self, value: ApiKeyId) -> Self {
        self.api_key_id = Some(value);
        self
    }

    pub fn status(mut self, value: BrowserStatus) -> Self {
        self.status = Some(value);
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

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn expires_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.expires_at = Some(value);
        self
    }

    pub fn stopped_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.stopped_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BrowserItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`browser_id`](BrowserItemBuilder::browser_id)
    /// - [`organization_id`](BrowserItemBuilder::organization_id)
    /// - [`status`](BrowserItemBuilder::status)
    /// - [`created_at`](BrowserItemBuilder::created_at)
    /// - [`expires_at`](BrowserItemBuilder::expires_at)
    pub fn build(self) -> Result<BrowserItem, BuildError> {
        Ok(BrowserItem {
            browser_id: self.browser_id.ok_or_else(|| BuildError::missing_field("browser_id"))?,
            organization_id: self.organization_id.ok_or_else(|| BuildError::missing_field("organization_id"))?,
            pod_id: self.pod_id,
            inbox_id: self.inbox_id,
            api_key_id: self.api_key_id,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            stealth: self.stealth,
            proxy: self.proxy,
            created_at: self.created_at.ok_or_else(|| BuildError::missing_field("created_at"))?,
            expires_at: self.expires_at.ok_or_else(|| BuildError::missing_field("expires_at"))?,
            stopped_at: self.stopped_at,
        })
    }
}
