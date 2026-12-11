pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PodsAuditLogsListQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<Limit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<PageToken>,
    /// Read oldest first. Use `true` to poll: the page ends 60 seconds before now, and
    /// `next_page_token` is always returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ascending: Option<Ascending>,
    /// Return events stored at or after this time, in UTC. Without `after` or a
    /// `page_token`, an ascending read starts at the oldest event kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<After>,
    /// Return events stored before this time, in UTC. Must be later than `after`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<Before>,
}

impl PodsAuditLogsListQueryRequest {
    pub fn builder() -> PodsAuditLogsListQueryRequestBuilder {
        <PodsAuditLogsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PodsAuditLogsListQueryRequestBuilder {
    limit: Option<Limit>,
    page_token: Option<PageToken>,
    ascending: Option<Ascending>,
    after: Option<After>,
    before: Option<Before>,
}

impl PodsAuditLogsListQueryRequestBuilder {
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

    pub fn after(mut self, value: After) -> Self {
        self.after = Some(value);
        self
    }

    pub fn before(mut self, value: Before) -> Self {
        self.before = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PodsAuditLogsListQueryRequest`].
    pub fn build(self) -> Result<PodsAuditLogsListQueryRequest, BuildError> {
        Ok(PodsAuditLogsListQueryRequest {
            limit: self.limit,
            page_token: self.page_token,
            ascending: self.ascending,
            after: self.after,
            before: self.before,
        })
    }
}

