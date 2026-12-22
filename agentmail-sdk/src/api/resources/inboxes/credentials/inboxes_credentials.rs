use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct CredentialsClient2 {
    pub http_client: HttpClient,
}

impl CredentialsClient2 {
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
    ///         .inboxes
    ///         .credentials
    ///         .list(
    ///             &InboxesInboxID("inbox_id".to_string()),
    ///             &InboxesCredentialsListQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        inbox_id: &InboxesInboxId,
        request: &InboxesCredentialsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListCredentialsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v0/inboxes/{}/credentials", inbox_id.0),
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
    ///         .inboxes
    ///         .credentials
    ///         .create(
    ///             &InboxesInboxID("inbox_id".to_string()),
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
        inbox_id: &InboxesInboxId,
        request: &CreateCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<Credential, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v0/inboxes/{}/credentials", inbox_id.0),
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
    ///         .inboxes
    ///         .credentials
    ///         .search(
    ///             &InboxesInboxID("inbox_id".to_string()),
    ///             &InboxesCredentialsSearchQueryRequest {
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
        inbox_id: &InboxesInboxId,
        request: &InboxesCredentialsSearchQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListCredentialsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v0/inboxes/{}/credentials/search", inbox_id.0),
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
    ///         .inboxes
    ///         .credentials
    ///         .register(
    ///             &InboxesInboxID("inbox_id".to_string()),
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
        inbox_id: &InboxesInboxId,
        request: &RegisterPasskeyRequest,
        options: Option<RequestOptions>,
    ) -> Result<RegisterPasskeyResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v0/inboxes/{}/credentials/register", inbox_id.0),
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
    ///         .inboxes
    ///         .credentials
    ///         .assert(
    ///             &InboxesInboxID("inbox_id".to_string()),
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
        inbox_id: &InboxesInboxId,
        request: &AssertCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<AssertCredentialResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v0/inboxes/{}/credentials/assert", inbox_id.0),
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
    ///         .inboxes
    ///         .credentials
    ///         .get(
    ///             &InboxesInboxID("inbox_id".to_string()),
    ///             &CredentialID("credential_id".to_string()),
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        inbox_id: &InboxesInboxId,
        credential_id: &CredentialId,
        options: Option<RequestOptions>,
    ) -> Result<Credential, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v0/inboxes/{}/credentials/{}", inbox_id.0, credential_id.0),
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
    ///         .inboxes
    ///         .credentials
    ///         .delete(
    ///             &InboxesInboxID("inbox_id".to_string()),
    ///             &CredentialID("credential_id".to_string()),
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        inbox_id: &InboxesInboxId,
        credential_id: &CredentialId,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v0/inboxes/{}/credentials/{}", inbox_id.0, credential_id.0),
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
    ///         .inboxes
    ///         .credentials
    ///         .update(
    ///             &InboxesInboxID("inbox_id".to_string()),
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
        inbox_id: &InboxesInboxId,
        credential_id: &CredentialId,
        request: &UpdateCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<Credential, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v0/inboxes/{}/credentials/{}", inbox_id.0, credential_id.0),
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
    ///         .inboxes
    ///         .credentials
    ///         .rotate(
    ///             &InboxesInboxID("inbox_id".to_string()),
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
        inbox_id: &InboxesInboxId,
        credential_id: &CredentialId,
        request: &RotateCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<Credential, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v0/inboxes/{}/credentials/{}/rotate",
                    inbox_id.0, credential_id.0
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
    ///         .inboxes
    ///         .credentials
    ///         .retrieve(
    ///             &InboxesInboxID("inbox_id".to_string()),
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
        inbox_id: &InboxesInboxId,
        credential_id: &CredentialId,
        request: &RetrieveCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<RetrieveCredentialResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v0/inboxes/{}/credentials/{}/retrieve",
                    inbox_id.0, credential_id.0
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
    ///         .inboxes
    ///         .credentials
    ///         .sign(
    ///             &InboxesInboxID("inbox_id".to_string()),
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
        inbox_id: &InboxesInboxId,
        credential_id: &CredentialId,
        request: &SignCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<SignCredentialResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v0/inboxes/{}/credentials/{}/sign",
                    inbox_id.0, credential_id.0
                ),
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
    ///         .inboxes
    ///         .credentials
    ///         .proxy(
    ///             &InboxesInboxID("inbox_id".to_string()),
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
        inbox_id: &InboxesInboxId,
        credential_id: &CredentialId,
        request: &ProxyCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<ProxyCredentialResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v0/inboxes/{}/credentials/{}/proxy",
                    inbox_id.0, credential_id.0
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
