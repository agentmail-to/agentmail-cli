pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A signature AgentMail adds to every message the inbox sends: send,
/// reply, reply-all, forward, and drafts, including scheduled ones. It goes
/// right after your content, above any quoted or forwarded message. It is
/// not added again when your body already contains it, and it is not added
/// to Visa TAP messages.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct InboxesInboxSignature {
    /// Signature for the plain-text part. At most 1,000 characters.
    #[serde(default)]
    pub text: String,
    /// Signature for the HTML part. At most 4,000 characters, so link images
    /// by URL rather than embedding them. When omitted, the HTML part gets
    /// `text` with its line breaks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
}

impl InboxesInboxSignature {
    pub fn builder() -> InboxesInboxSignatureBuilder {
        <InboxesInboxSignatureBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InboxesInboxSignatureBuilder {
    text: Option<String>,
    html: Option<String>,
}

impl InboxesInboxSignatureBuilder {
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    pub fn html(mut self, value: impl Into<String>) -> Self {
        self.html = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`InboxesInboxSignature`].
    /// This method will fail if any of the following fields are not set:
    /// - [`text`](InboxesInboxSignatureBuilder::text)
    pub fn build(self) -> Result<InboxesInboxSignature, BuildError> {
        Ok(InboxesInboxSignature {
            text: self.text.ok_or_else(|| BuildError::missing_field("text"))?,
            html: self.html,
        })
    }
}
