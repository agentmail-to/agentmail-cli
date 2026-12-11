use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct SmartLabelsClient {
    pub http_client: HttpClient,
}

impl SmartLabelsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Get the smart labels the organization defines. Every inbox in the organization uses them,
    /// unless its pod or the inbox defines a smart label with the same name. Needs an
    /// organization-scoped API key.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail smart-labels get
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
    ///     client.smart_labels.get(None).await;
    /// }
    /// ```
    pub async fn get(&self, options: Option<RequestOptions>) -> Result<SmartLabels, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v0/smart-labels", None, None, options)
            .await
    }

    /// Set the organization's smart labels. The list replaces the current one. Needs an
    /// organization-scoped API key with `pod_update`, in an organization that has completed agent verification and is in
    /// AgentMail Labs.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail smart-labels update --json '{"smart_labels": [{"name": "invoice", "description": "Is this an invoice or a receipt?"}]}'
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
    ///         .smart_labels
    ///         .update(
    ///             &UpdateSmartLabelsRequest {
    ///                 smart_labels: vec![SmartLabelInput {
    ///                     name: SmartLabelName("name".to_string()),
    ///                     description: "description".to_string(),
    ///                     ..Default::default()
    ///                 }],
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        request: &UpdateSmartLabelsRequest,
        options: Option<RequestOptions>,
    ) -> Result<SmartLabels, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                "v0/smart-labels",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Remove all of the organization's smart labels. Labels they already added stay on their
    /// messages. Succeeds when the organization defines none. Needs an organization-scoped API key with
    /// `pod_update`, in an organization that has completed agent verification. It doesn't need AgentMail Labs, so an
    /// organization that left Labs can still remove them.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail smart-labels delete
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
    ///     client.smart_labels.delete(None).await;
    /// }
    /// ```
    pub async fn delete(&self, options: Option<RequestOptions>) -> Result<SmartLabels, ApiError> {
        self.http_client
            .execute_request(Method::DELETE, "v0/smart-labels", None, None, options)
            .await
    }
}
