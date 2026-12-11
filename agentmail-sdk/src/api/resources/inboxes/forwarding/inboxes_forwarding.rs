use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct ForwardingClient2 {
    pub http_client: HttpClient,
}

impl ForwardingClient2 {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Get the forwarding this inbox sets. When the inbox sets nothing, `destinations` is `null` and
    /// the inbox uses its pod's forwarding, or the organization's when the pod sets none.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail inboxes forwarding get --inbox-id <inbox_id>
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
    ///         .forwarding
    ///         .get(&InboxesInboxID("inbox_id".to_string()), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        inbox_id: &InboxesInboxId,
        options: Option<RequestOptions>,
    ) -> Result<Forwarding, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v0/inboxes/{}/forwarding", inbox_id.0),
                None,
                None,
                options,
            )
            .await
    }

    /// Set the addresses this inbox forwards to. The list replaces the inbox's current one and any pod
    /// or organization list for this inbox; lists are never combined. Send an empty list to stop this
    /// inbox forwarding even when its pod or the organization forwards. An address that is not
    /// verified is saved but receives nothing until it is verified.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail inboxes forwarding update --inbox-id <inbox_id> --destinations ops@example.com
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
    ///         .forwarding
    ///         .update(
    ///             &InboxesInboxID("inbox_id".to_string()),
    ///             &UpdateForwardingRequest {
    ///                 destinations: vec![ForwardingDestination("destinations".to_string())],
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
        request: &UpdateForwardingRequest,
        options: Option<RequestOptions>,
    ) -> Result<UpdateForwardingResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("v0/inboxes/{}/forwarding", inbox_id.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Remove this inbox's own forwarding, so the inbox uses its pod's or the organization's forwarding
    /// again. Verified addresses stay verified. Returns `not_found` when the inbox sets no forwarding.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail inboxes forwarding delete --inbox-id <inbox_id>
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
    ///         .forwarding
    ///         .delete(&InboxesInboxID("inbox_id".to_string()), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        inbox_id: &InboxesInboxId,
        options: Option<RequestOptions>,
    ) -> Result<Forwarding, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v0/inboxes/{}/forwarding", inbox_id.0),
                None,
                None,
                options,
            )
            .await
    }
}
