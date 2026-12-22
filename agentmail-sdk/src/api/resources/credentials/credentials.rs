use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct CredentialsClient {
    pub http_client: HttpClient,
}

impl CredentialsClient {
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
    ///         .credentials
    ///         .list(
    ///             &CredentialsListQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &CredentialsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListCredentialsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v0/credentials",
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
    ///         .credentials
    ///         .create(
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
        request: &CreateCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<Credential, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v0/credentials",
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
    ///         .credentials
    ///         .search(
    ///             &CredentialsSearchQueryRequest {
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
        request: &CredentialsSearchQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListCredentialsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v0/credentials/search",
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
    ///         .credentials
    ///         .get(&CredentialID("credential_id".to_string()), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        credential_id: &CredentialId,
        options: Option<RequestOptions>,
    ) -> Result<Credential, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v0/credentials/{}", credential_id.0),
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
    ///         .credentials
    ///         .delete(&CredentialID("credential_id".to_string()), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        credential_id: &CredentialId,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v0/credentials/{}", credential_id.0),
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
    ///         .credentials
    ///         .update(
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
        credential_id: &CredentialId,
        request: &UpdateCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<Credential, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v0/credentials/{}", credential_id.0),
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
    ///         .credentials
    ///         .register(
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
        request: &RegisterPasskeyRequest,
        options: Option<RequestOptions>,
    ) -> Result<RegisterPasskeyResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v0/credentials/register",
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
    ///         .credentials
    ///         .rotate(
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
        credential_id: &CredentialId,
        request: &RotateCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<Credential, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v0/credentials/{}/rotate", credential_id.0),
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
    ///         .credentials
    ///         .retrieve(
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
        credential_id: &CredentialId,
        request: &RetrieveCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<RetrieveCredentialResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v0/credentials/{}/retrieve", credential_id.0),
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
    ///         .credentials
    ///         .sign(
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
        credential_id: &CredentialId,
        request: &SignCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<SignCredentialResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v0/credentials/{}/sign", credential_id.0),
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
    ///         .credentials
    ///         .assert(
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
        request: &AssertCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<AssertCredentialResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v0/credentials/assert",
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
    ///         .credentials
    ///         .proxy(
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
        credential_id: &CredentialId,
        request: &ProxyCredentialRequest,
        options: Option<RequestOptions>,
    ) -> Result<ProxyCredentialResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v0/credentials/{}/proxy", credential_id.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
