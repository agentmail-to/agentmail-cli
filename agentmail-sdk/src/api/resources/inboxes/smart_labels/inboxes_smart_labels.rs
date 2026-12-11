use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct SmartLabelsClient2 {
    pub http_client: HttpClient,
}

impl SmartLabelsClient2 {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Get the smart labels this inbox defines, and in `inherited` its pod's and the organization's.
    /// The inbox uses all of them. An inbox's smart label replaces any pod or organization smart
    /// label of the same name, and `overridden` marks the inherited ones replaced.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail inboxes smart-labels get --inbox-id <inbox_id>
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
    ///         .smart_labels
    ///         .get(&InboxesInboxID("inbox_id".to_string()), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        inbox_id: &InboxesInboxId,
        options: Option<RequestOptions>,
    ) -> Result<SmartLabels, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v0/inboxes/{}/smart-labels", inbox_id.0),
                None,
                None,
                options,
            )
            .await
    }

    /// Set this inbox's smart labels. The list replaces the inbox's current one. Needs an API key with
    /// `inbox_update`, in an organization that has completed agent verification and is in AgentMail
    /// Labs.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail inboxes smart-labels update --inbox-id <inbox_id> --json '{"smart_labels": [{"name": "pr-review", "description": "Is someone asking me to review a pull request?"}]}'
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
    ///         .smart_labels
    ///         .update(
    ///             &InboxesInboxID("inbox_id".to_string()),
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
        inbox_id: &InboxesInboxId,
        request: &UpdateSmartLabelsRequest,
        options: Option<RequestOptions>,
    ) -> Result<SmartLabels, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("v0/inboxes/{}/smart-labels", inbox_id.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Remove all of this inbox's smart labels, so it uses only its pod's and the organization's.
    /// Labels they already added stay on their messages. Succeeds when the inbox defines none. Needs an
    /// API key with `inbox_update`, in an organization that has completed agent verification. It
    /// doesn't need AgentMail Labs.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail inboxes smart-labels delete --inbox-id <inbox_id>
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
    ///         .smart_labels
    ///         .delete(&InboxesInboxID("inbox_id".to_string()), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        inbox_id: &InboxesInboxId,
        options: Option<RequestOptions>,
    ) -> Result<SmartLabels, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v0/inboxes/{}/smart-labels", inbox_id.0),
                None,
                None,
                options,
            )
            .await
    }
}
