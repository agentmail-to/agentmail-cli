pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Credential {
    #[serde(flatten)]
    pub credential_item_fields: CredentialItem,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_key: Option<CredentialPublicKey>,
    #[serde(default)]
    pub version: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_used_at: Option<DateTime<FixedOffset>>,
}

impl Credential {
    pub fn builder() -> CredentialBuilder {
        <CredentialBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CredentialBuilder {
    credential_item_fields: Option<CredentialItem>,
    public_key: Option<CredentialPublicKey>,
    version: Option<i64>,
    last_used_at: Option<DateTime<FixedOffset>>,
}

impl CredentialBuilder {
    pub fn credential_item_fields(mut self, value: CredentialItem) -> Self {
        self.credential_item_fields = Some(value);
        self
    }

    pub fn public_key(mut self, value: CredentialPublicKey) -> Self {
        self.public_key = Some(value);
        self
    }

    pub fn version(mut self, value: i64) -> Self {
        self.version = Some(value);
        self
    }

    pub fn last_used_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.last_used_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Credential`].
    /// This method will fail if any of the following fields are not set:
    /// - [`credential_item_fields`](CredentialBuilder::credential_item_fields)
    /// - [`version`](CredentialBuilder::version)
    pub fn build(self) -> Result<Credential, BuildError> {
        Ok(Credential {
            credential_item_fields: self.credential_item_fields.ok_or_else(|| BuildError::missing_field("credential_item_fields"))?,
            public_key: self.public_key,
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
            last_used_at: self.last_used_at,
        })
    }
}
