pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CredentialItem {
    #[serde(default)]
    pub credential_id: CredentialId,
    #[serde(default)]
    pub organization_id: OrganizationId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pod_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbox_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<CredentialKey>,
    pub r#type: CredentialType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<CredentialName>,
    #[serde(default)]
    pub origins: Vec<CredentialOrigin>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<CredentialUser>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rp: Option<CredentialRp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub totp: Option<TotpSettings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth: Option<ApiKeyAuth>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<CredentialExpiresAt>,
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub updated_at: DateTime<FixedOffset>,
}

impl CredentialItem {
    pub fn builder() -> CredentialItemBuilder {
        <CredentialItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CredentialItemBuilder {
    credential_id: Option<CredentialId>,
    organization_id: Option<OrganizationId>,
    pod_id: Option<String>,
    inbox_id: Option<String>,
    key: Option<CredentialKey>,
    r#type: Option<CredentialType>,
    name: Option<CredentialName>,
    origins: Option<Vec<CredentialOrigin>>,
    user: Option<CredentialUser>,
    rp: Option<CredentialRp>,
    totp: Option<TotpSettings>,
    auth: Option<ApiKeyAuth>,
    expires_at: Option<CredentialExpiresAt>,
    created_at: Option<DateTime<FixedOffset>>,
    updated_at: Option<DateTime<FixedOffset>>,
}

impl CredentialItemBuilder {
    pub fn credential_id(mut self, value: CredentialId) -> Self {
        self.credential_id = Some(value);
        self
    }

    pub fn organization_id(mut self, value: OrganizationId) -> Self {
        self.organization_id = Some(value);
        self
    }

    pub fn pod_id(mut self, value: impl Into<String>) -> Self {
        self.pod_id = Some(value.into());
        self
    }

    pub fn inbox_id(mut self, value: impl Into<String>) -> Self {
        self.inbox_id = Some(value.into());
        self
    }

    pub fn key(mut self, value: CredentialKey) -> Self {
        self.key = Some(value);
        self
    }

    pub fn r#type(mut self, value: CredentialType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn name(mut self, value: CredentialName) -> Self {
        self.name = Some(value);
        self
    }

    pub fn origins(mut self, value: Vec<CredentialOrigin>) -> Self {
        self.origins = Some(value);
        self
    }

    pub fn user(mut self, value: CredentialUser) -> Self {
        self.user = Some(value);
        self
    }

    pub fn rp(mut self, value: CredentialRp) -> Self {
        self.rp = Some(value);
        self
    }

    pub fn totp(mut self, value: TotpSettings) -> Self {
        self.totp = Some(value);
        self
    }

    pub fn auth(mut self, value: ApiKeyAuth) -> Self {
        self.auth = Some(value);
        self
    }

    pub fn expires_at(mut self, value: CredentialExpiresAt) -> Self {
        self.expires_at = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CredentialItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`credential_id`](CredentialItemBuilder::credential_id)
    /// - [`organization_id`](CredentialItemBuilder::organization_id)
    /// - [`r#type`](CredentialItemBuilder::r#type)
    /// - [`origins`](CredentialItemBuilder::origins)
    /// - [`created_at`](CredentialItemBuilder::created_at)
    /// - [`updated_at`](CredentialItemBuilder::updated_at)
    pub fn build(self) -> Result<CredentialItem, BuildError> {
        Ok(CredentialItem {
            credential_id: self.credential_id.ok_or_else(|| BuildError::missing_field("credential_id"))?,
            organization_id: self.organization_id.ok_or_else(|| BuildError::missing_field("organization_id"))?,
            pod_id: self.pod_id,
            inbox_id: self.inbox_id,
            key: self.key,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
            name: self.name,
            origins: self.origins.ok_or_else(|| BuildError::missing_field("origins"))?,
            user: self.user,
            rp: self.rp,
            totp: self.totp,
            auth: self.auth,
            expires_at: self.expires_at,
            created_at: self.created_at.ok_or_else(|| BuildError::missing_field("created_at"))?,
            updated_at: self.updated_at.ok_or_else(|| BuildError::missing_field("updated_at"))?,
        })
    }
}
