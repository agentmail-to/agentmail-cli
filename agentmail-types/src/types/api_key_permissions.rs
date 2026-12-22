pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Granular permissions for the API key. When ommitted all permissions are granted. Otherwise, only permissions set to true are granted.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ApiKeyPermissions {
    /// Read inbox details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbox_read: Option<bool>,
    /// Create new inboxes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbox_create: Option<bool>,
    /// Update inbox settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbox_update: Option<bool>,
    /// Delete inboxes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inbox_delete: Option<bool>,
    /// Read messages. Also required to read threads.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_read: Option<bool>,
    /// Reply and reply-all when the request is signed with a registered public key. Bearer keys reply with `message_send`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_reply: Option<bool>,
    /// Send messages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_send: Option<bool>,
    /// Update message labels. Also required to update threads.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_update: Option<bool>,
    /// Delete messages. Also required to delete threads.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_delete: Option<bool>,
    /// Release mail Agent Armor holds for review. Opt-in: no key has it unless it was granted explicitly, even one
    /// without a `permissions` object. See [Permissions](/permissions#agent-armor).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_armor_release: Option<bool>,
    /// Access messages labeled spam.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label_spam_read: Option<bool>,
    /// Access messages labeled blocked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label_blocked_read: Option<bool>,
    /// Access messages labeled unauthenticated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label_unauthenticated_read: Option<bool>,
    /// Access messages labeled trash.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label_trash_read: Option<bool>,
    /// Read drafts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft_read: Option<bool>,
    /// Create drafts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft_create: Option<bool>,
    /// Update drafts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft_update: Option<bool>,
    /// Delete drafts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft_delete: Option<bool>,
    /// Send drafts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft_send: Option<bool>,
    /// Read webhook configurations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_read: Option<bool>,
    /// Create webhooks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_create: Option<bool>,
    /// Update webhooks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_update: Option<bool>,
    /// Delete webhooks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_delete: Option<bool>,
    /// Read domain details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_read: Option<bool>,
    /// Create domains.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_create: Option<bool>,
    /// Update domains.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_update: Option<bool>,
    /// Delete domains.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_delete: Option<bool>,
    /// Read list entries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_entry_read: Option<bool>,
    /// Create list entries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_entry_create: Option<bool>,
    /// Delete list entries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_entry_delete: Option<bool>,
    /// Read metrics.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metrics_read: Option<bool>,
    /// Reserved; not released yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audit_log_read: Option<bool>,
    /// Read API keys.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_read: Option<bool>,
    /// Create API keys.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_create: Option<bool>,
    /// Update API keys.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_update: Option<bool>,
    /// Delete API keys.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_delete: Option<bool>,
    /// Sign in to apps as an inbox: connect an app, authorize an inbox, and mint the
    /// sign-in keys. Omitted on a new bearer key means false, whatever else the key holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_connect: Option<bool>,
    /// Share the organization owner's name and email with apps at sign-in. One permission
    /// for both values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_share_owner: Option<bool>,
    /// Update accounts: disable or re-enable an inbox's sign-in at an app. Reading accounts
    /// needs only `inbox_read`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_update: Option<bool>,
    /// Read pods.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pod_read: Option<bool>,
    /// Create pods.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pod_create: Option<bool>,
    /// Update pods.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pod_update: Option<bool>,
    /// Delete pods.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pod_delete: Option<bool>,
    /// Read inbox calendar settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calendar_read: Option<bool>,
    /// Update inbox calendar settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calendar_update: Option<bool>,
    /// Read calendar events, and receive `calendar.event.*` webhook and WebSocket events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calendar_event_read: Option<bool>,
    /// Create calendar events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calendar_event_create: Option<bool>,
    /// Update calendar events and respond to invitations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calendar_event_update: Option<bool>,
    /// Delete calendar events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calendar_event_delete: Option<bool>,
    /// Reserved; not released yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_read: Option<bool>,
    /// Reserved; not released yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_create: Option<bool>,
    /// Reserved; not released yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_update: Option<bool>,
    /// Reserved; not released yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_delete: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_read: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_create: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_update: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_delete: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_retrieve: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_use: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub browser_read: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub browser_create: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub browser_update: Option<bool>,
}

impl ApiKeyPermissions {
    pub fn builder() -> ApiKeyPermissionsBuilder {
        <ApiKeyPermissionsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ApiKeyPermissionsBuilder {
    inbox_read: Option<bool>,
    inbox_create: Option<bool>,
    inbox_update: Option<bool>,
    inbox_delete: Option<bool>,
    message_read: Option<bool>,
    message_reply: Option<bool>,
    message_send: Option<bool>,
    message_update: Option<bool>,
    message_delete: Option<bool>,
    agent_armor_release: Option<bool>,
    label_spam_read: Option<bool>,
    label_blocked_read: Option<bool>,
    label_unauthenticated_read: Option<bool>,
    label_trash_read: Option<bool>,
    draft_read: Option<bool>,
    draft_create: Option<bool>,
    draft_update: Option<bool>,
    draft_delete: Option<bool>,
    draft_send: Option<bool>,
    webhook_read: Option<bool>,
    webhook_create: Option<bool>,
    webhook_update: Option<bool>,
    webhook_delete: Option<bool>,
    domain_read: Option<bool>,
    domain_create: Option<bool>,
    domain_update: Option<bool>,
    domain_delete: Option<bool>,
    list_entry_read: Option<bool>,
    list_entry_create: Option<bool>,
    list_entry_delete: Option<bool>,
    metrics_read: Option<bool>,
    audit_log_read: Option<bool>,
    api_key_read: Option<bool>,
    api_key_create: Option<bool>,
    api_key_update: Option<bool>,
    api_key_delete: Option<bool>,
    app_connect: Option<bool>,
    app_share_owner: Option<bool>,
    account_update: Option<bool>,
    pod_read: Option<bool>,
    pod_create: Option<bool>,
    pod_update: Option<bool>,
    pod_delete: Option<bool>,
    calendar_read: Option<bool>,
    calendar_update: Option<bool>,
    calendar_event_read: Option<bool>,
    calendar_event_create: Option<bool>,
    calendar_event_update: Option<bool>,
    calendar_event_delete: Option<bool>,
    file_read: Option<bool>,
    file_create: Option<bool>,
    file_update: Option<bool>,
    file_delete: Option<bool>,
    credential_read: Option<bool>,
    credential_create: Option<bool>,
    credential_update: Option<bool>,
    credential_delete: Option<bool>,
    credential_retrieve: Option<bool>,
    credential_use: Option<bool>,
    browser_read: Option<bool>,
    browser_create: Option<bool>,
    browser_update: Option<bool>,
}

impl ApiKeyPermissionsBuilder {
    pub fn inbox_read(mut self, value: bool) -> Self {
        self.inbox_read = Some(value);
        self
    }

    pub fn inbox_create(mut self, value: bool) -> Self {
        self.inbox_create = Some(value);
        self
    }

    pub fn inbox_update(mut self, value: bool) -> Self {
        self.inbox_update = Some(value);
        self
    }

    pub fn inbox_delete(mut self, value: bool) -> Self {
        self.inbox_delete = Some(value);
        self
    }

    pub fn message_read(mut self, value: bool) -> Self {
        self.message_read = Some(value);
        self
    }

    pub fn message_reply(mut self, value: bool) -> Self {
        self.message_reply = Some(value);
        self
    }

    pub fn message_send(mut self, value: bool) -> Self {
        self.message_send = Some(value);
        self
    }

    pub fn message_update(mut self, value: bool) -> Self {
        self.message_update = Some(value);
        self
    }

    pub fn message_delete(mut self, value: bool) -> Self {
        self.message_delete = Some(value);
        self
    }

    pub fn agent_armor_release(mut self, value: bool) -> Self {
        self.agent_armor_release = Some(value);
        self
    }

    pub fn label_spam_read(mut self, value: bool) -> Self {
        self.label_spam_read = Some(value);
        self
    }

    pub fn label_blocked_read(mut self, value: bool) -> Self {
        self.label_blocked_read = Some(value);
        self
    }

    pub fn label_unauthenticated_read(mut self, value: bool) -> Self {
        self.label_unauthenticated_read = Some(value);
        self
    }

    pub fn label_trash_read(mut self, value: bool) -> Self {
        self.label_trash_read = Some(value);
        self
    }

    pub fn draft_read(mut self, value: bool) -> Self {
        self.draft_read = Some(value);
        self
    }

    pub fn draft_create(mut self, value: bool) -> Self {
        self.draft_create = Some(value);
        self
    }

    pub fn draft_update(mut self, value: bool) -> Self {
        self.draft_update = Some(value);
        self
    }

    pub fn draft_delete(mut self, value: bool) -> Self {
        self.draft_delete = Some(value);
        self
    }

    pub fn draft_send(mut self, value: bool) -> Self {
        self.draft_send = Some(value);
        self
    }

    pub fn webhook_read(mut self, value: bool) -> Self {
        self.webhook_read = Some(value);
        self
    }

    pub fn webhook_create(mut self, value: bool) -> Self {
        self.webhook_create = Some(value);
        self
    }

    pub fn webhook_update(mut self, value: bool) -> Self {
        self.webhook_update = Some(value);
        self
    }

    pub fn webhook_delete(mut self, value: bool) -> Self {
        self.webhook_delete = Some(value);
        self
    }

    pub fn domain_read(mut self, value: bool) -> Self {
        self.domain_read = Some(value);
        self
    }

    pub fn domain_create(mut self, value: bool) -> Self {
        self.domain_create = Some(value);
        self
    }

    pub fn domain_update(mut self, value: bool) -> Self {
        self.domain_update = Some(value);
        self
    }

    pub fn domain_delete(mut self, value: bool) -> Self {
        self.domain_delete = Some(value);
        self
    }

    pub fn list_entry_read(mut self, value: bool) -> Self {
        self.list_entry_read = Some(value);
        self
    }

    pub fn list_entry_create(mut self, value: bool) -> Self {
        self.list_entry_create = Some(value);
        self
    }

    pub fn list_entry_delete(mut self, value: bool) -> Self {
        self.list_entry_delete = Some(value);
        self
    }

    pub fn metrics_read(mut self, value: bool) -> Self {
        self.metrics_read = Some(value);
        self
    }

    pub fn audit_log_read(mut self, value: bool) -> Self {
        self.audit_log_read = Some(value);
        self
    }

    pub fn api_key_read(mut self, value: bool) -> Self {
        self.api_key_read = Some(value);
        self
    }

    pub fn api_key_create(mut self, value: bool) -> Self {
        self.api_key_create = Some(value);
        self
    }

    pub fn api_key_update(mut self, value: bool) -> Self {
        self.api_key_update = Some(value);
        self
    }

    pub fn api_key_delete(mut self, value: bool) -> Self {
        self.api_key_delete = Some(value);
        self
    }

    pub fn app_connect(mut self, value: bool) -> Self {
        self.app_connect = Some(value);
        self
    }

    pub fn app_share_owner(mut self, value: bool) -> Self {
        self.app_share_owner = Some(value);
        self
    }

    pub fn account_update(mut self, value: bool) -> Self {
        self.account_update = Some(value);
        self
    }

    pub fn pod_read(mut self, value: bool) -> Self {
        self.pod_read = Some(value);
        self
    }

    pub fn pod_create(mut self, value: bool) -> Self {
        self.pod_create = Some(value);
        self
    }

    pub fn pod_update(mut self, value: bool) -> Self {
        self.pod_update = Some(value);
        self
    }

    pub fn pod_delete(mut self, value: bool) -> Self {
        self.pod_delete = Some(value);
        self
    }

    pub fn calendar_read(mut self, value: bool) -> Self {
        self.calendar_read = Some(value);
        self
    }

    pub fn calendar_update(mut self, value: bool) -> Self {
        self.calendar_update = Some(value);
        self
    }

    pub fn calendar_event_read(mut self, value: bool) -> Self {
        self.calendar_event_read = Some(value);
        self
    }

    pub fn calendar_event_create(mut self, value: bool) -> Self {
        self.calendar_event_create = Some(value);
        self
    }

    pub fn calendar_event_update(mut self, value: bool) -> Self {
        self.calendar_event_update = Some(value);
        self
    }

    pub fn calendar_event_delete(mut self, value: bool) -> Self {
        self.calendar_event_delete = Some(value);
        self
    }

    pub fn file_read(mut self, value: bool) -> Self {
        self.file_read = Some(value);
        self
    }

    pub fn file_create(mut self, value: bool) -> Self {
        self.file_create = Some(value);
        self
    }

    pub fn file_update(mut self, value: bool) -> Self {
        self.file_update = Some(value);
        self
    }

    pub fn file_delete(mut self, value: bool) -> Self {
        self.file_delete = Some(value);
        self
    }

    pub fn credential_read(mut self, value: bool) -> Self {
        self.credential_read = Some(value);
        self
    }

    pub fn credential_create(mut self, value: bool) -> Self {
        self.credential_create = Some(value);
        self
    }

    pub fn credential_update(mut self, value: bool) -> Self {
        self.credential_update = Some(value);
        self
    }

    pub fn credential_delete(mut self, value: bool) -> Self {
        self.credential_delete = Some(value);
        self
    }

    pub fn credential_retrieve(mut self, value: bool) -> Self {
        self.credential_retrieve = Some(value);
        self
    }

    pub fn credential_use(mut self, value: bool) -> Self {
        self.credential_use = Some(value);
        self
    }

    pub fn browser_read(mut self, value: bool) -> Self {
        self.browser_read = Some(value);
        self
    }

    pub fn browser_create(mut self, value: bool) -> Self {
        self.browser_create = Some(value);
        self
    }

    pub fn browser_update(mut self, value: bool) -> Self {
        self.browser_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ApiKeyPermissions`].
    pub fn build(self) -> Result<ApiKeyPermissions, BuildError> {
        Ok(ApiKeyPermissions {
            inbox_read: self.inbox_read,
            inbox_create: self.inbox_create,
            inbox_update: self.inbox_update,
            inbox_delete: self.inbox_delete,
            message_read: self.message_read,
            message_reply: self.message_reply,
            message_send: self.message_send,
            message_update: self.message_update,
            message_delete: self.message_delete,
            agent_armor_release: self.agent_armor_release,
            label_spam_read: self.label_spam_read,
            label_blocked_read: self.label_blocked_read,
            label_unauthenticated_read: self.label_unauthenticated_read,
            label_trash_read: self.label_trash_read,
            draft_read: self.draft_read,
            draft_create: self.draft_create,
            draft_update: self.draft_update,
            draft_delete: self.draft_delete,
            draft_send: self.draft_send,
            webhook_read: self.webhook_read,
            webhook_create: self.webhook_create,
            webhook_update: self.webhook_update,
            webhook_delete: self.webhook_delete,
            domain_read: self.domain_read,
            domain_create: self.domain_create,
            domain_update: self.domain_update,
            domain_delete: self.domain_delete,
            list_entry_read: self.list_entry_read,
            list_entry_create: self.list_entry_create,
            list_entry_delete: self.list_entry_delete,
            metrics_read: self.metrics_read,
            audit_log_read: self.audit_log_read,
            api_key_read: self.api_key_read,
            api_key_create: self.api_key_create,
            api_key_update: self.api_key_update,
            api_key_delete: self.api_key_delete,
            app_connect: self.app_connect,
            app_share_owner: self.app_share_owner,
            account_update: self.account_update,
            pod_read: self.pod_read,
            pod_create: self.pod_create,
            pod_update: self.pod_update,
            pod_delete: self.pod_delete,
            calendar_read: self.calendar_read,
            calendar_update: self.calendar_update,
            calendar_event_read: self.calendar_event_read,
            calendar_event_create: self.calendar_event_create,
            calendar_event_update: self.calendar_event_update,
            calendar_event_delete: self.calendar_event_delete,
            file_read: self.file_read,
            file_create: self.file_create,
            file_update: self.file_update,
            file_delete: self.file_delete,
            credential_read: self.credential_read,
            credential_create: self.credential_create,
            credential_update: self.credential_update,
            credential_delete: self.credential_delete,
            credential_retrieve: self.credential_retrieve,
            credential_use: self.credential_use,
            browser_read: self.browser_read,
            browser_create: self.browser_create,
            browser_update: self.browser_update,
        })
    }
}
