use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct ForwardingClient {
    pub http_client: HttpClient,
}

impl ForwardingClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Get the forwarding the organization sets. Pods and inboxes that set no forwarding of their own
    /// use this list. Needs an organization-scoped API key.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail forwarding get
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
    ///     client.forwarding.get(None).await;
    /// }
    /// ```
    pub async fn get(&self, options: Option<RequestOptions>) -> Result<Forwarding, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v0/forwarding", None, None, options)
            .await
    }

    /// Set the addresses the organization forwards to. The list replaces the current one. An address
    /// that is not verified is saved but receives nothing until it is verified. Needs an
    /// organization-scoped API key in an organization that has completed agent verification.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail forwarding update --destinations ops@example.com --destinations archive@example.com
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
    ///         .forwarding
    ///         .update(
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
        request: &UpdateForwardingRequest,
        options: Option<RequestOptions>,
    ) -> Result<UpdateForwardingResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                "v0/forwarding",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Remove the organization's forwarding, so its inboxes stop forwarding unless their pod or the
    /// inbox sets its own. Verified addresses stay verified, so adding one again needs no new code.
    /// Returns `not_found` when the organization sets no forwarding.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail forwarding delete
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
    ///     client.forwarding.delete(None).await;
    /// }
    /// ```
    pub async fn delete(&self, options: Option<RequestOptions>) -> Result<Forwarding, ApiError> {
        self.http_client
            .execute_request(Method::DELETE, "v0/forwarding", None, None, options)
            .await
    }

    /// Email a confirmation code to an address, so it can receive forwarded mail once confirmed.
    /// Verification belongs to the organization: once verified, the address can be used at the
    /// organization, any pod and any inbox. Starting again replaces any code already sent to the
    /// address. Needs an organization- or pod-scoped API key in an organization that has completed
    /// agent verification.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail forwarding start-verification --destination ops@example.com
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
    ///         .forwarding
    ///         .start_verification(
    ///             &StartForwardingVerificationRequest {
    ///                 destination: ForwardingDestination("destination".to_string()),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn start_verification(
        &self,
        request: &StartForwardingVerificationRequest,
        options: Option<RequestOptions>,
    ) -> Result<ForwardingVerificationStarted, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v0/forwarding/verifications",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Submit the code emailed by Start Verification to verify the address. A code allows 10 wrong
    /// attempts, then stops working even with the right code, and Start Verification sends a new one.
    /// Needs an organization- or pod-scoped API key in an organization that has completed agent
    /// verification.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail forwarding confirm-verification --destination ops@example.com --code 7KQ2M-XW9PD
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
    ///         .forwarding
    ///         .confirm_verification(
    ///             &ConfirmForwardingVerificationRequest {
    ///                 destination: ForwardingDestination("destination".to_string()),
    ///                 code: "code".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn confirm_verification(
        &self,
        request: &ConfirmForwardingVerificationRequest,
        options: Option<RequestOptions>,
    ) -> Result<ForwardingVerificationConfirmed, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v0/forwarding/verifications/confirm",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
