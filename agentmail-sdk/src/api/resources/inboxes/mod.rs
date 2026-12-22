use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub mod accounts;
pub use accounts::AccountsClient2;
pub mod api_keys;
pub use api_keys::ApiKeysClient2;
pub mod browsers;
pub use browsers::BrowsersClient2;
pub mod calendar;
pub use calendar::CalendarClient;
pub mod credentials;
pub use credentials::CredentialsClient2;
pub mod drafts;
pub use drafts::DraftsClient2;
pub mod events;
pub use events::EventsClient;
pub mod files;
pub use files::FilesClient;
pub mod forwarding;
pub use forwarding::ForwardingClient2;
pub mod lists;
pub use lists::ListsClient2;
pub mod messages;
pub use messages::MessagesClient;
pub mod metrics;
pub use metrics::MetricsClient2;
pub mod smart_labels;
pub use smart_labels::SmartLabelsClient2;
pub mod threads;
pub use threads::ThreadsClient2;
pub mod webhooks;
pub use webhooks::WebhooksClient2;
pub struct InboxesClient {
    pub http_client: HttpClient,
    pub accounts: AccountsClient2,
    pub api_keys: ApiKeysClient2,
    pub browsers: BrowsersClient2,
    pub calendar: CalendarClient,
    pub credentials: CredentialsClient2,
    pub drafts: DraftsClient2,
    pub events: EventsClient,
    pub files: FilesClient,
    pub forwarding: ForwardingClient2,
    pub lists: ListsClient2,
    pub messages: MessagesClient,
    pub metrics: MetricsClient2,
    pub smart_labels: SmartLabelsClient2,
    pub threads: ThreadsClient2,
    pub webhooks: WebhooksClient2,
}

impl InboxesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
            accounts: AccountsClient2::new(config.clone())?,
            api_keys: ApiKeysClient2::new(config.clone())?,
            browsers: BrowsersClient2::new(config.clone())?,
            calendar: CalendarClient::new(config.clone())?,
            credentials: CredentialsClient2::new(config.clone())?,
            drafts: DraftsClient2::new(config.clone())?,
            events: EventsClient::new(config.clone())?,
            files: FilesClient::new(config.clone())?,
            forwarding: ForwardingClient2::new(config.clone())?,
            lists: ListsClient2::new(config.clone())?,
            messages: MessagesClient::new(config.clone())?,
            metrics: MetricsClient2::new(config.clone())?,
            smart_labels: SmartLabelsClient2::new(config.clone())?,
            threads: ThreadsClient2::new(config.clone())?,
            webhooks: WebhooksClient2::new(config.clone())?,
        })
    }

    /// **CLI:**
    /// ```bash
    /// agentmail inboxes list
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
    ///         .inboxes
    ///         .list(
    ///             &InboxesListQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &InboxesListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<InboxesListInboxesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v0/inboxes",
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
    /// agentmail inboxes create --display-name "My Agent" --username myagent --domain agentmail.to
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
    ///         .inboxes
    ///         .create(
    ///             &InboxesCreateInboxRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &InboxesCreateInboxRequest,
        options: Option<RequestOptions>,
    ) -> Result<InboxesInbox, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v0/inboxes",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Searches inboxes in the organization by address or display name, ranked
    /// by relevance. Each word in the query matches the start of a word in the
    /// address or display name, so `sup` matches `support@example.com` but
    /// `port` does not. An exact address match always ranks first. `limit`
    /// cannot exceed 100. A page can be empty and still carry a
    /// `next_page_token`; keep paging until the token is absent.
    ///
    /// # Arguments
    ///
    /// * `q` - Address or display name to search for. Matches word prefixes. Must be 2 to 256 characters.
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
    ///         .inboxes
    ///         .search(
    ///             &InboxesSearchQueryRequest {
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
        request: &InboxesSearchQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<InboxesSearchInboxesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v0/inboxes/search",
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
    /// agentmail inboxes get --inbox-id <inbox_id>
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
    ///         .inboxes
    ///         .get(&InboxesInboxID("inbox_id".to_string()), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        inbox_id: &InboxesInboxId,
        options: Option<RequestOptions>,
    ) -> Result<InboxesInbox, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v0/inboxes/{}", inbox_id.0),
                None,
                None,
                options,
            )
            .await
    }

    /// Deletion is asynchronous. A `202` means it has started. While it runs, requests for this inbox return `409` `resource_deleting`. Poll `GET /v0/inboxes/{inbox_id}` until it returns `404`, then the address is free. If the inbox still has its own API keys, delete returns `409` `cannot_delete`: revoke those keys first.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail inboxes delete --inbox-id <inbox_id>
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
    ///         .inboxes
    ///         .delete(&InboxesInboxID("inbox_id".to_string()), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        inbox_id: &InboxesInboxId,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v0/inboxes/{}", inbox_id.0),
                None,
                None,
                options,
            )
            .await
    }

    /// **CLI:**
    /// ```bash
    /// agentmail inboxes update --inbox-id <inbox_id> --display-name "Updated Name"
    /// ```
    ///
    /// To deactivate an inbox, set `status` to `deactivated`; set it back to
    /// `active` to reactivate it. To deactivate it later, set `deactivate_at`.
    /// See [Deactivating an inbox](/inboxes#deactivating-an-inbox).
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
    ///         .inboxes
    ///         .update(
    ///             &InboxesInboxID("inbox_id".to_string()),
    ///             &InboxesUpdateInboxRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        inbox_id: &InboxesInboxId,
        request: &InboxesUpdateInboxRequest,
        options: Option<RequestOptions>,
    ) -> Result<InboxesInbox, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v0/inboxes/{}", inbox_id.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Authorizes the AgentID sign-in a client is already waiting in, for the
    /// inbox in the path, and returns the ID of the pending public key it will
    /// activate. Read the key with Get API Key. A repeat for the same token,
    /// inbox, and bearer returns the same key ID. A `403` `AppSignupLimitError`
    /// means the app accepts no more sign-ups from your organization.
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
    ///         .inboxes
    ///         .authorize(
    ///             &InboxesInboxID("inbox_id".to_string()),
    ///             &InboxesAuthorizeInboxRequest {
    ///                 auth_token: AuthToken("auth_token".to_string()),
    ///                 accept_disclosure: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn authorize(
        &self,
        inbox_id: &InboxesInboxId,
        request: &InboxesAuthorizeInboxRequest,
        options: Option<RequestOptions>,
    ) -> Result<InboxesAuthorizeInboxResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v0/inboxes/{}/authorize", inbox_id.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
