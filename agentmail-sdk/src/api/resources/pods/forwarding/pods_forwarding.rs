use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct ForwardingClient3 {
    pub http_client: HttpClient,
}

impl ForwardingClient3 {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Get the forwarding this pod sets. Its inboxes that set no forwarding of their own use this
    /// list. When the pod sets nothing, `destinations` is `null` and the pod uses the organization's
    /// forwarding.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail pods forwarding get --pod-id <pod_id>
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
    ///         .forwarding
    ///         .get(&PodsPodID("pod_id".to_string()), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        pod_id: &PodsPodId,
        options: Option<RequestOptions>,
    ) -> Result<Forwarding, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v0/pods/{}/forwarding", pod_id.0),
                None,
                None,
                options,
            )
            .await
    }

    /// Set the addresses this pod forwards to. The list replaces the pod's current one and the
    /// organization's list for this pod; lists are never combined. Send an empty list to stop
    /// forwarding in this pod even when the organization forwards. An address that is not verified is
    /// saved but receives nothing until it is verified.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail pods forwarding update --pod-id <pod_id> --destinations ops@example.com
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
    ///         .forwarding
    ///         .update(
    ///             &PodsPodID("pod_id".to_string()),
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
        pod_id: &PodsPodId,
        request: &UpdateForwardingRequest,
        options: Option<RequestOptions>,
    ) -> Result<UpdateForwardingResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("v0/pods/{}/forwarding", pod_id.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Remove this pod's own forwarding, so the pod uses the organization's forwarding again. Verified
    /// addresses stay verified. Returns `not_found` when the pod sets no forwarding.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail pods forwarding delete --pod-id <pod_id>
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
    ///         .forwarding
    ///         .delete(&PodsPodID("pod_id".to_string()), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        pod_id: &PodsPodId,
        options: Option<RequestOptions>,
    ) -> Result<Forwarding, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v0/pods/{}/forwarding", pod_id.0),
                None,
                None,
                options,
            )
            .await
    }
}
