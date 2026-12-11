use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct AuditLogsClient2 {
    pub http_client: HttpClient,
}

impl AuditLogsClient2 {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Every create, update, and delete in the pod, with who made it, when, and which resources
    /// it applied to. Paging, ordering, and the 60-second delay on ascending reads work as in
    /// [List Audit Logs](/api-reference/audit-logs/list).
    ///
    /// Requires the `audit_log_read` permission. An organization-scoped key can read any pod; a
    /// pod-scoped key reads only its own. An inbox-scoped key gets a `403`.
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
    ///         .pods
    ///         .audit_logs
    ///         .list(
    ///             &PodsPodID("pod_id".to_string()),
    ///             &PodsAuditLogsListQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        pod_id: &PodsPodId,
        request: &PodsAuditLogsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListAuditLogsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v0/pods/{}/audit-logs", pod_id.0),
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
