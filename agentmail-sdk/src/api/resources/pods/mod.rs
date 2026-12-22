use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub mod accounts;
pub use accounts::AccountsClient3;
pub mod api_keys;
pub use api_keys::ApiKeysClient3;
pub mod audit_logs;
pub use audit_logs::AuditLogsClient2;
pub mod browsers;
pub use browsers::BrowsersClient3;
pub mod credentials;
pub use credentials::CredentialsClient3;
pub mod domains;
pub use domains::DomainsClient2;
pub mod drafts;
pub use drafts::DraftsClient3;
pub mod forwarding;
pub use forwarding::ForwardingClient3;
pub mod inboxes;
pub use inboxes::InboxesClient2;
pub mod lists;
pub use lists::ListsClient3;
pub mod metrics;
pub use metrics::MetricsClient3;
pub mod smart_labels;
pub use smart_labels::SmartLabelsClient3;
pub mod threads;
pub use threads::ThreadsClient3;
pub mod webhooks;
pub use webhooks::WebhooksClient3;
pub struct PodsClient {
    pub http_client: HttpClient,
    pub accounts: AccountsClient3,
    pub api_keys: ApiKeysClient3,
    pub audit_logs: AuditLogsClient2,
    pub browsers: BrowsersClient3,
    pub credentials: CredentialsClient3,
    pub domains: DomainsClient2,
    pub drafts: DraftsClient3,
    pub forwarding: ForwardingClient3,
    pub inboxes: InboxesClient2,
    pub lists: ListsClient3,
    pub metrics: MetricsClient3,
    pub smart_labels: SmartLabelsClient3,
    pub threads: ThreadsClient3,
    pub webhooks: WebhooksClient3,
}

impl PodsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
            accounts: AccountsClient3::new(config.clone())?,
            api_keys: ApiKeysClient3::new(config.clone())?,
            audit_logs: AuditLogsClient2::new(config.clone())?,
            browsers: BrowsersClient3::new(config.clone())?,
            credentials: CredentialsClient3::new(config.clone())?,
            domains: DomainsClient2::new(config.clone())?,
            drafts: DraftsClient3::new(config.clone())?,
            forwarding: ForwardingClient3::new(config.clone())?,
            inboxes: InboxesClient2::new(config.clone())?,
            lists: ListsClient3::new(config.clone())?,
            metrics: MetricsClient3::new(config.clone())?,
            smart_labels: SmartLabelsClient3::new(config.clone())?,
            threads: ThreadsClient3::new(config.clone())?,
            webhooks: WebhooksClient3::new(config.clone())?,
        })
    }

    /// **CLI:**
    /// ```bash
    /// agentmail pods list
    /// ```
    ///
    /// # Arguments
    ///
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
    ///         .list(
    ///             &PodsListQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &PodsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PodsListPodsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v0/pods",
                None,
                QueryBuilder::new()
                    .serialize("limit", request.limit.clone())
                    .serialize("page_token", request.page_token.clone())
                    .serialize("ascending", request.ascending.clone())
                    .build(),
                options,
            )
            .await
    }

    /// **CLI:**
    /// ```bash
    /// agentmail pods create --client-id my-pod
    /// ```
    ///
    /// # Arguments
    ///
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
    ///         .create(
    ///             &PodsCreatePodRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &PodsCreatePodRequest,
        options: Option<RequestOptions>,
    ) -> Result<PodsPod, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v0/pods",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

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
    ///         .search(
    ///             &PodsSearchQueryRequest {
    ///                 q: "q".to_string(),
    ///                 limit: None,
    ///                 page_token: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn search(
        &self,
        request: &PodsSearchQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PodsListPodsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v0/pods/search",
                None,
                QueryBuilder::new()
                    .string("q", request.q.clone())
                    .serialize("limit", request.limit.clone())
                    .serialize("page_token", request.page_token.clone())
                    .build(),
                options,
            )
            .await
    }

    /// **CLI:**
    /// ```bash
    /// agentmail pods get --pod-id <pod_id>
    /// ```
    ///
    /// # Arguments
    ///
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
    ///         .get(&PodsPodID("pod_id".to_string()), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        pod_id: &PodsPodId,
        options: Option<RequestOptions>,
    ) -> Result<PodsPod, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v0/pods/{}", pod_id.0),
                None,
                None,
                options,
            )
            .await
    }

    /// **CLI:**
    /// ```bash
    /// agentmail pods delete --pod-id <pod_id>
    /// ```
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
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
    ///         .delete(&PodsPodID("pod_id".to_string()), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        pod_id: &PodsPodId,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v0/pods/{}", pod_id.0),
                None,
                None,
                options,
            )
            .await
    }
}
