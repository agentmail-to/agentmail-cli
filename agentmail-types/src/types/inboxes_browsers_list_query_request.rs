pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InboxesBrowsersListQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<Limit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<PageToken>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ascending: Option<Ascending>,
    #[serde(default)]
    pub status: Vec<Option<BrowserStatus>>,
}

impl InboxesBrowsersListQueryRequest {
    pub fn builder() -> InboxesBrowsersListQueryRequestBuilder {
        <InboxesBrowsersListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InboxesBrowsersListQueryRequestBuilder {
    limit: Option<Limit>,
    page_token: Option<PageToken>,
    ascending: Option<Ascending>,
    status: Option<Vec<Option<BrowserStatus>>>,
}

impl InboxesBrowsersListQueryRequestBuilder {
    pub fn limit(mut self, value: Limit) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn page_token(mut self, value: PageToken) -> Self {
        self.page_token = Some(value);
        self
    }

    pub fn ascending(mut self, value: Ascending) -> Self {
        self.ascending = Some(value);
        self
    }

    pub fn status(mut self, value: Vec<Option<BrowserStatus>>) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InboxesBrowsersListQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](InboxesBrowsersListQueryRequestBuilder::status)
    pub fn build(self) -> Result<InboxesBrowsersListQueryRequest, BuildError> {
        Ok(InboxesBrowsersListQueryRequest {
            limit: self.limit,
            page_token: self.page_token,
            ascending: self.ascending,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}

