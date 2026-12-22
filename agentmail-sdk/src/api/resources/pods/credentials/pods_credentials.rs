use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct CredentialsClient3 {
    pub http_client: HttpClient,
}

impl CredentialsClient3 {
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
    ///         .pods
    ///         .credentials
    ///         .list(
    ///             &PodsPodID("pod_id".to_string()),
    ///             &PodsCredentialsListQueryRequest {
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
        request: &PodsCredentialsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListCredentialsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v0/pods/{}/credentials", pod_id.0),
                None,
                QueryBuilder::new()
                    .serialize("limit", request.limit.clone())
                    .serialize("page_token", request.page_token.clone())
                    .serialize("ascending", request.ascending.clone())
                    .serialize("origin", request.origin.clone())
                    .serialize("rp_id", request.rp_id.clone())
                    .serialize("site", request.site.clone())
                    .serialize("name", request.name.clone())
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
    ///         .pods
    ///         .credentials
    ///         .create(
    ///             &PodsPodID("pod_id".to_string()),
    ///             &CreateCredentialRequest::CreateCredentialRequestZero(CreateCredentialRequestZero {
    ///                 create_password_credential_fields: CreatePasswordCredential {
    ///                     origins: vec![CredentialOrigin("origins".to_string())],
    ///                     user: PasswordUser {
    ///                         name: "name".to_string(),
    ///                         ..Default::default()
    ///                     },
    ///                     ..Default::default()
    ///                 },
    ///                 r#type: CreateCredentialRequestZeroType::Password,
    ///             }),
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        pod_id: &PodsPodId,
        request: &CreateCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<Credential, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v0/pods/{}/credentials", pod_id.0),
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
    ///         .credentials
    ///         .search(
    ///             &PodsPodID("pod_id".to_string()),
    ///             &PodsCredentialsSearchQueryRequest {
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
        pod_id: &PodsPodId,
        request: &PodsCredentialsSearchQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListCredentialsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v0/pods/{}/credentials/search", pod_id.0),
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
    ///         .credentials
    ///         .register(
    ///             &PodsPodID("pod_id".to_string()),
    ///             &RegisterPasskeyRequest {
    ///                 origin: "origin".to_string(),
    ///                 options: PublicKeyCredentialCreationOptions {
    ///                     rp: PublicKeyCredentialRpEntity {
    ///                         ..Default::default()
    ///                     },
    ///                     user: PublicKeyCredentialUserEntity {
    ///                         id: "id".to_string(),
    ///                         ..Default::default()
    ///                     },
    ///                     challenge: "challenge".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn register(
        &self,
        pod_id: &PodsPodId,
        request: &RegisterPasskeyRequest,
        options: Option<RequestOptions>,
    ) -> Result<RegisterPasskeyResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v0/pods/{}/credentials/register", pod_id.0),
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
    ///         .credentials
    ///         .assert(
    ///             &PodsPodID("pod_id".to_string()),
    ///             &AssertCredentialRequest {
    ///                 origin: "origin".to_string(),
    ///                 options: PublicKeyCredentialRequestOptions {
    ///                     challenge: "challenge".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn assert(
        &self,
        pod_id: &PodsPodId,
        request: &AssertCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<AssertCredentialResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v0/pods/{}/credentials/assert", pod_id.0),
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
    ///         .credentials
    ///         .get(
    ///             &PodsPodID("pod_id".to_string()),
    ///             &CredentialID("credential_id".to_string()),
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        pod_id: &PodsPodId,
        credential_id: &CredentialId,
        options: Option<RequestOptions>,
    ) -> Result<Credential, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v0/pods/{}/credentials/{}", pod_id.0, credential_id.0),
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
    ///         .pods
    ///         .credentials
    ///         .delete(
    ///             &PodsPodID("pod_id".to_string()),
    ///             &CredentialID("credential_id".to_string()),
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        pod_id: &PodsPodId,
        credential_id: &CredentialId,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v0/pods/{}/credentials/{}", pod_id.0, credential_id.0),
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
    ///         .pods
    ///         .credentials
    ///         .update(
    ///             &PodsPodID("pod_id".to_string()),
    ///             &CredentialID("credential_id".to_string()),
    ///             &UpdateCredentialRequest {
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
        credential_id: &CredentialId,
        request: &UpdateCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<Credential, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v0/pods/{}/credentials/{}", pod_id.0, credential_id.0),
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
    ///         .credentials
    ///         .rotate(
    ///             &PodsPodID("pod_id".to_string()),
    ///             &CredentialID("credential_id".to_string()),
    ///             &RotateCredentialRequest::RotateCredentialRequestZero(RotateCredentialRequestZero {
    ///                 rotate_password_credential_fields: RotatePasswordCredential {
    ///                     ..Default::default()
    ///                 },
    ///                 r#type: RotateCredentialRequestZeroType::Password,
    ///             }),
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn rotate(
        &self,
        pod_id: &PodsPodId,
        credential_id: &CredentialId,
        request: &RotateCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<Credential, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v0/pods/{}/credentials/{}/rotate",
                    pod_id.0, credential_id.0
                ),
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
    ///         .credentials
    ///         .retrieve(
    ///             &PodsPodID("pod_id".to_string()),
    ///             &CredentialID("credential_id".to_string()),
    ///             &RetrieveCredentialRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn retrieve(
        &self,
        pod_id: &PodsPodId,
        credential_id: &CredentialId,
        request: &RetrieveCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<RetrieveCredentialResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v0/pods/{}/credentials/{}/retrieve",
                    pod_id.0, credential_id.0
                ),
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
    ///         .credentials
    ///         .sign(
    ///             &PodsPodID("pod_id".to_string()),
    ///             &CredentialID("credential_id".to_string()),
    ///             &SignCredentialRequest {
    ///                 data: "data".to_string(),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn sign(
        &self,
        pod_id: &PodsPodId,
        credential_id: &CredentialId,
        request: &SignCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<SignCredentialResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v0/pods/{}/credentials/{}/sign", pod_id.0, credential_id.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Sends one request to the credential's API with its stored key added, and returns the API's whole answer as JSON.
    ///
    /// To stream the answer, or to call the API with its own SDK, use the stream route instead: see [Streaming API Calls With a Stored Key](https://docs.agentmail.to/proxy-stream).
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
    ///         .credentials
    ///         .proxy(
    ///             &PodsPodID("pod_id".to_string()),
    ///             &CredentialID("credential_id".to_string()),
    ///             &ProxyCredentialRequest {
    ///                 url: "url".to_string(),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn proxy(
        &self,
        pod_id: &PodsPodId,
        credential_id: &CredentialId,
        request: &ProxyCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<ProxyCredentialResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v0/pods/{}/credentials/{}/proxy", pod_id.0, credential_id.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
