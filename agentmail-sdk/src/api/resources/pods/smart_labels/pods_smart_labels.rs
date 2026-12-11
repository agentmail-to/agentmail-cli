use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct SmartLabelsClient3 {
    pub http_client: HttpClient,
}

impl SmartLabelsClient3 {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Get the smart labels this pod defines, and in `inherited` the organization's. Every inbox in
    /// the pod uses both, unless the inbox defines a smart label with the same name. A pod's smart
    /// label replaces the organization's of the same name.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail pods smart-labels get --pod-id <pod_id>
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
    ///         .smart_labels
    ///         .get(&PodsPodID("pod_id".to_string()), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        pod_id: &PodsPodId,
        options: Option<RequestOptions>,
    ) -> Result<SmartLabels, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v0/pods/{}/smart-labels", pod_id.0),
                None,
                None,
                options,
            )
            .await
    }

    /// Set this pod's smart labels. The list replaces the pod's current one. Needs an organization-
    /// or pod-scoped API key with `pod_update`, in an organization that has completed agent verification and is in
    /// AgentMail Labs.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail pods smart-labels update --pod-id <pod_id> --json '{"smart_labels": [{"name": "urgent", "description": "Is a customer blocked right now?", "threshold": 0.9}]}'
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
    ///         .smart_labels
    ///         .update(
    ///             &PodsPodID("pod_id".to_string()),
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
        pod_id: &PodsPodId,
        request: &UpdateSmartLabelsRequest,
        options: Option<RequestOptions>,
    ) -> Result<SmartLabels, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("v0/pods/{}/smart-labels", pod_id.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Remove all of this pod's smart labels, so its inboxes use only the organization's and their
    /// own. Labels they already added stay on their messages. Succeeds when the pod defines none. Needs
    /// an organization- or pod-scoped API key with `pod_update`, in an organization that has completed
    /// agent verification. It doesn't need AgentMail Labs.
    ///
    /// **CLI:**
    /// ```bash
    /// agentmail pods smart-labels delete --pod-id <pod_id>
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
    ///         .smart_labels
    ///         .delete(&PodsPodID("pod_id".to_string()), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        pod_id: &PodsPodId,
        options: Option<RequestOptions>,
    ) -> Result<SmartLabels, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v0/pods/{}/smart-labels", pod_id.0),
                None,
                None,
                options,
            )
            .await
    }
}
