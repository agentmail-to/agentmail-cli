use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct BrowsersClient {
    pub http_client: HttpClient,
}

impl BrowsersClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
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
    ///         .browsers
    ///         .list(
    ///             &BrowsersListQueryRequest {
    ///                 limit: None,
    ///                 page_token: None,
    ///                 ascending: None,
    ///                 status: vec![],
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &BrowsersListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListBrowsersResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v0/browsers",
                None,
                QueryBuilder::new()
                    .serialize("limit", request.limit.clone())
                    .serialize("page_token", request.page_token.clone())
                    .serialize("ascending", request.ascending.clone())
                    .serialize_array("status", request.status.clone())
                    .build(),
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
    ///         .browsers
    ///         .create(
    ///             &CreateBrowserRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateBrowserRequest,
        options: Option<RequestOptions>,
    ) -> Result<Browser, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v0/browsers",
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
    ///         .browsers
    ///         .get(&BrowserID("browser_id".to_string()), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        browser_id: &BrowserId,
        options: Option<RequestOptions>,
    ) -> Result<Browser, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v0/browsers/{}", browser_id.0),
                None,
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
    ///         .browsers
    ///         .update(
    ///             &BrowserID("browser_id".to_string()),
    ///             &UpdateBrowserRequest {
    ///                 status: UpdateBrowserStatus::Stopped,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        browser_id: &BrowserId,
        request: &UpdateBrowserRequest,
        options: Option<RequestOptions>,
    ) -> Result<BrowserItem, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v0/browsers/{}", browser_id.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
