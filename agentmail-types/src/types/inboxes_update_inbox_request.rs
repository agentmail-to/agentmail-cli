pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct InboxesUpdateInboxRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<InboxesDisplayName>,
    /// `deactivated` stops the inbox sending and receiving mail; `active`
    /// reactivates it. Mail that arrived while the inbox was deactivated is
    /// not delivered on reactivation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<InboxesInboxStatus>,
    /// Schedule a deactivation, or move one already scheduled. Send null to
    /// cancel it. Only an organization- or pod-scoped API key can change it;
    /// an inbox-scoped key gets `403`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deactivate_at: Option<InboxesDeactivateAt>,
    /// Set or replace the inbox's signature. Send null to remove it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<InboxesInboxSignature>,
    /// Metadata to merge into the inbox's existing metadata. Keys you include
    /// are added or overwritten; keys you omit are left unchanged. To remove a
    /// single key, send it with a null value. To clear all metadata, send
    /// `metadata` as null. Sending an empty object is rejected; use null to
    /// clear. Each update must include at least one of `display_name`,
    /// `status`, `deactivate_at`, `signature`, or `metadata`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<InboxesUpdateMetadata>,
}

impl InboxesUpdateInboxRequest {
    pub fn builder() -> InboxesUpdateInboxRequestBuilder {
        <InboxesUpdateInboxRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InboxesUpdateInboxRequestBuilder {
    display_name: Option<InboxesDisplayName>,
    status: Option<InboxesInboxStatus>,
    deactivate_at: Option<InboxesDeactivateAt>,
    signature: Option<InboxesInboxSignature>,
    metadata: Option<InboxesUpdateMetadata>,
}

impl InboxesUpdateInboxRequestBuilder {
    pub fn display_name(mut self, value: InboxesDisplayName) -> Self {
        self.display_name = Some(value);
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

    pub fn metadata(mut self, value: InboxesUpdateMetadata) -> Self {
        self.metadata = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InboxesUpdateInboxRequest`].
    pub fn build(self) -> Result<InboxesUpdateInboxRequest, BuildError> {
        Ok(InboxesUpdateInboxRequest {
            display_name: self.display_name,
            status: self.status,
            deactivate_at: self.deactivate_at,
            signature: self.signature,
            metadata: self.metadata,
        })
    }
}
