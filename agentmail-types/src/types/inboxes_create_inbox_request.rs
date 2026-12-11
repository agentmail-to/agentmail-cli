pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct InboxesCreateInboxRequest {
    /// Username of address. Randomly generated if not specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Domain of address. Must be a verified domain, or any subdomain of a
    /// verified domain that has subdomains enabled (e.g., `bot.example.com`).
    /// Defaults to `agentmail.to`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<InboxesDisplayName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<InboxesClientId>,
    /// Set `deactivated` to create the inbox deactivated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<InboxesInboxStatus>,
    /// Schedule the inbox to deactivate at this time, for example when a fixed term ends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deactivate_at: Option<InboxesDeactivateAt>,
    /// Signature to add to every message the inbox sends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<InboxesInboxSignature>,
    /// Custom metadata to attach to the inbox.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<InboxesMetadata>,
}

impl InboxesCreateInboxRequest {
    pub fn builder() -> InboxesCreateInboxRequestBuilder {
        <InboxesCreateInboxRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InboxesCreateInboxRequestBuilder {
    username: Option<String>,
    domain: Option<String>,
    display_name: Option<InboxesDisplayName>,
    client_id: Option<InboxesClientId>,
    status: Option<InboxesInboxStatus>,
    deactivate_at: Option<InboxesDeactivateAt>,
    signature: Option<InboxesInboxSignature>,
    metadata: Option<InboxesMetadata>,
}

impl InboxesCreateInboxRequestBuilder {
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    pub fn domain(mut self, value: impl Into<String>) -> Self {
        self.domain = Some(value.into());
        self
    }

    pub fn display_name(mut self, value: InboxesDisplayName) -> Self {
        self.display_name = Some(value);
        self
    }

    pub fn client_id(mut self, value: InboxesClientId) -> Self {
        self.client_id = Some(value);
        self
    }

    pub fn status(mut self, value: InboxesInboxStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn deactivate_at(mut self, value: InboxesDeactivateAt) -> Self {
        self.deactivate_at = Some(value);
        self
    }

    pub fn signature(mut self, value: InboxesInboxSignature) -> Self {
        self.signature = Some(value);
        self
    }

    pub fn metadata(mut self, value: InboxesMetadata) -> Self {
        self.metadata = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InboxesCreateInboxRequest`].
    pub fn build(self) -> Result<InboxesCreateInboxRequest, BuildError> {
        Ok(InboxesCreateInboxRequest {
            username: self.username,
            domain: self.domain,
            display_name: self.display_name,
            client_id: self.client_id,
            status: self.status,
            deactivate_at: self.deactivate_at,
            signature: self.signature,
            metadata: self.metadata,
        })
    }
}
