pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateApiKeyResponse {
    #[serde(default)]
    pub api_key_id: ApiKeyId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<ApiKeyClientId>,
    /// API key.
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub prefix: Prefix,
    #[serde(default)]
    pub name: Name,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pod_id: Option<PodScopeId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbox_id: Option<InboxScopeId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<ApiKeyPermissions>,
    #[serde(default)]
    pub created_at: CreatedAt,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<ExpiresAt>,
}

impl CreateApiKeyResponse {
    pub fn builder() -> CreateApiKeyResponseBuilder {
        <CreateApiKeyResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateApiKeyResponseBuilder {
    api_key_id: Option<ApiKeyId>,
    client_id: Option<ApiKeyClientId>,
    api_key: Option<String>,
    prefix: Option<Prefix>,
    name: Option<Name>,
    pod_id: Option<PodScopeId>,
    inbox_id: Option<InboxScopeId>,
    permissions: Option<ApiKeyPermissions>,
    created_at: Option<CreatedAt>,
    expires_at: Option<ExpiresAt>,
}

impl CreateApiKeyResponseBuilder {
    pub fn api_key_id(mut self, value: ApiKeyId) -> Self {
        self.api_key_id = Some(value);
        self
    }

    pub fn client_id(mut self, value: ApiKeyClientId) -> Self {
        self.client_id = Some(value);
        self
    }

    pub fn api_key(mut self, value: impl Into<String>) -> Self {
        self.api_key = Some(value.into());
        self
    }

    pub fn prefix(mut self, value: Prefix) -> Self {
        self.prefix = Some(value);
        self
    }

    pub fn name(mut self, value: Name) -> Self {
        self.name = Some(value);
        self
    }

    pub fn pod_id(mut self, value: PodScopeId) -> Self {
        self.pod_id = Some(value);
        self
    }

    pub fn inbox_id(mut self, value: InboxScopeId) -> Self {
        self.inbox_id = Some(value);
        self
    }

    pub fn permissions(mut self, value: ApiKeyPermissions) -> Self {
        self.permissions = Some(value);
        self
    }

    pub fn created_at(mut self, value: CreatedAt) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn expires_at(mut self, value: ExpiresAt) -> Self {
        self.expires_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateApiKeyResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`api_key_id`](CreateApiKeyResponseBuilder::api_key_id)
    /// - [`api_key`](CreateApiKeyResponseBuilder::api_key)
    /// - [`prefix`](CreateApiKeyResponseBuilder::prefix)
    /// - [`name`](CreateApiKeyResponseBuilder::name)
    /// - [`created_at`](CreateApiKeyResponseBuilder::created_at)
    pub fn build(self) -> Result<CreateApiKeyResponse, BuildError> {
        Ok(CreateApiKeyResponse {
            api_key_id: self.api_key_id.ok_or_else(|| BuildError::missing_field("api_key_id"))?,
            client_id: self.client_id,
            api_key: self.api_key.ok_or_else(|| BuildError::missing_field("api_key"))?,
            prefix: self.prefix.ok_or_else(|| BuildError::missing_field("prefix"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            pod_id: self.pod_id,
            inbox_id: self.inbox_id,
            permissions: self.permissions,
            created_at: self.created_at.ok_or_else(|| BuildError::missing_field("created_at"))?,
            expires_at: self.expires_at,
        })
    }
}
