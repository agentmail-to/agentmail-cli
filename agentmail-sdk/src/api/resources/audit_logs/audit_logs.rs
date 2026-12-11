use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct AuditLogsClient {
    pub http_client: HttpClient,
}

impl AuditLogsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Every create, update, and delete in the organization, with who made it, when, and which
    /// resources it applied to. Read it in ascending order with `page_token` to feed a SIEM:
    /// ascending reads return only events stored at least 60 seconds ago, so a poller that
    /// keeps its token never skips one. Descending order, the default, returns the newest events
    /// first, including the last 60 seconds. Events are kept for 90 days.
    ///
    /// Requires the `audit_log_read` permission. An organization-scoped key reads the whole
    /// organization; a pod-scoped key reads its own pod. An inbox-scoped key gets a `403`.
    /// See [Audit Log](/audit-log).
    ///
    /// # Arguments
    ///
    /// * `ascending` - Read oldest first. Use `true` to poll: the page ends 60 seconds before now, and
    /// `next_page_token` is always returned.
    /// * `after` - Return events stored at or after this time, in UTC. Without `after` or a
    /// `page_token`, an ascending read starts at the oldest event kept.
    /// * `before` - Return events stored before this time, in UTC. Must be later than `after`.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use agentmail_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = AgentmailClient::new(config).expect("Failed to build client");
    ///     client
    ///         .audit_logs
    ///         .list(
    ///             &AuditLogsListQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &AuditLogsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListAuditLogsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v0/audit-logs",
                None,
                QueryBuilder::new()
                    .serialize("limit", request.limit.clone())
                    .serialize("page_token", request.page_token.clone())
                    .serialize("ascending", request.ascending.clone())
                    .serialize("after", request.after.clone())
                    .serialize("before", request.before.clone())
                    .build(),
                options,
            )
            .await
    }
}
