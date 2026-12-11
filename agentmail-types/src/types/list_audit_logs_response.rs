pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListAuditLogsResponse {
    #[serde(default)]
    pub count: Count,
    #[serde(default)]
    pub limit: Limit,
    /// Whether more events can be read now. When it is `false` in ascending order, you have
    /// caught up: store `next_page_token` and send it on your next poll.
    #[serde(default)]
    pub has_more: bool,
    /// Token for the next page. In ascending order it is always present, including on an empty
    /// page, and resumes after the last event you have read. In descending order it is present
    /// only when more events exist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_token: Option<PageToken>,
    /// Ordered by `event_id`, oldest first when `ascending` is `true` and newest first otherwise.
    #[serde(default)]
    pub audit_logs: Vec<AuditLog>,
}

impl ListAuditLogsResponse {
    pub fn builder() -> ListAuditLogsResponseBuilder {
        <ListAuditLogsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAuditLogsResponseBuilder {
    count: Option<Count>,
    limit: Option<Limit>,
    has_more: Option<bool>,
    next_page_token: Option<PageToken>,
    audit_logs: Option<Vec<AuditLog>>,
}

impl ListAuditLogsResponseBuilder {
    pub fn count(mut self, value: Count) -> Self {
        self.count = Some(value);
        self
    }

    pub fn limit(mut self, value: Limit) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    pub fn next_page_token(mut self, value: PageToken) -> Self {
        self.next_page_token = Some(value);
        self
    }

    pub fn audit_logs(mut self, value: Vec<AuditLog>) -> Self {
        self.audit_logs = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListAuditLogsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`count`](ListAuditLogsResponseBuilder::count)
    /// - [`limit`](ListAuditLogsResponseBuilder::limit)
    /// - [`has_more`](ListAuditLogsResponseBuilder::has_more)
    /// - [`audit_logs`](ListAuditLogsResponseBuilder::audit_logs)
    pub fn build(self) -> Result<ListAuditLogsResponse, BuildError> {
        Ok(ListAuditLogsResponse {
            count: self.count.ok_or_else(|| BuildError::missing_field("count"))?,
            limit: self.limit.ok_or_else(|| BuildError::missing_field("limit"))?,
            has_more: self.has_more.ok_or_else(|| BuildError::missing_field("has_more"))?,
            next_page_token: self.next_page_token,
            audit_logs: self.audit_logs.ok_or_else(|| BuildError::missing_field("audit_logs"))?,
        })
    }
}
