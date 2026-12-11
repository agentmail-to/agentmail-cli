pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InboxesCredentialsListQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<Limit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<PageToken>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ascending: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rp_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl InboxesCredentialsListQueryRequest {
    pub fn builder() -> InboxesCredentialsListQueryRequestBuilder {
        <InboxesCredentialsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InboxesCredentialsListQueryRequestBuilder {
    limit: Option<Limit>,
    page_token: Option<PageToken>,
    ascending: Option<bool>,
    origin: Option<String>,
    rp_id: Option<String>,
    site: Option<String>,
    name: Option<String>,
}

impl InboxesCredentialsListQueryRequestBuilder {
    pub fn limit(mut self, value: Limit) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn page_token(mut self, value: PageToken) -> Self {
        self.page_token = Some(value);
        self
    }

    pub fn ascending(mut self, value: bool) -> Self {
        self.ascending = Some(value);
        self
    }

    pub fn origin(mut self, value: impl Into<String>) -> Self {
        self.origin = Some(value.into());
        self
    }

    pub fn rp_id(mut self, value: impl Into<String>) -> Self {
        self.rp_id = Some(value.into());
        self
    }

    pub fn site(mut self, value: impl Into<String>) -> Self {
        self.site = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InboxesCredentialsListQueryRequest`].
    pub fn build(self) -> Result<InboxesCredentialsListQueryRequest, BuildError> {
        Ok(InboxesCredentialsListQueryRequest {
            limit: self.limit,
            page_token: self.page_token,
            ascending: self.ascending,
            origin: self.origin,
            rp_id: self.rp_id,
            site: self.site,
            name: self.name,
        })
    }
}

