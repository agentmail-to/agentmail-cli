//! Service clients and API endpoints
//!
//! This module contains client implementations for:
//!
//! - **Inboxes**
//! - **Pods**
//! - **Webhooks**
//! - **Accounts**
//! - **Agent**
//! - **ApiKeys**
//! - **Apps**
//! - **AuditLogs**
//! - **Auth**
//! - **Browsers**
//! - **Credentials**
//! - **Domains**
//! - **Drafts**
//! - **Forwarding**
//! - **Lists**
//! - **Metrics**
//! - **Organizations**
//! - **SmartLabels**
//! - **Threads**

use crate::{ApiError, ClientConfig};

pub mod accounts;
pub mod agent;
pub mod api_keys;
pub mod apps;
pub mod audit_logs;
pub mod auth;
pub mod browsers;
pub mod credentials;
pub mod domains;
pub mod drafts;
pub mod forwarding;
pub mod inboxes;
pub mod lists;
pub mod metrics;
pub mod organizations;
pub mod pods;
pub mod smart_labels;
pub mod threads;
pub mod webhooks;
pub struct ApiClient {
    pub config: ClientConfig,
    pub inboxes: InboxesClient,
    pub pods: PodsClient,
    pub webhooks: WebhooksClient,
    pub accounts: AccountsClient,
    pub agent: AgentClient,
    pub api_keys: ApiKeysClient,
    pub apps: AppsClient,
    pub audit_logs: AuditLogsClient,
    pub auth: AuthClient,
    pub browsers: BrowsersClient,
    pub credentials: CredentialsClient,
    pub domains: DomainsClient,
    pub drafts: DraftsClient,
    pub forwarding: ForwardingClient,
    pub lists: ListsClient,
    pub metrics: MetricsClient,
    pub organizations: OrganizationsClient,
    pub smart_labels: SmartLabelsClient,
    pub threads: ThreadsClient,
}

impl ApiClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            config: config.clone(),
            inboxes: InboxesClient::new(config.clone())?,
            pods: PodsClient::new(config.clone())?,
            webhooks: WebhooksClient::new(config.clone())?,
            accounts: AccountsClient::new(config.clone())?,
            agent: AgentClient::new(config.clone())?,
            api_keys: ApiKeysClient::new(config.clone())?,
            apps: AppsClient::new(config.clone())?,
            audit_logs: AuditLogsClient::new(config.clone())?,
            auth: AuthClient::new(config.clone())?,
            browsers: BrowsersClient::new(config.clone())?,
            credentials: CredentialsClient::new(config.clone())?,
            domains: DomainsClient::new(config.clone())?,
            drafts: DraftsClient::new(config.clone())?,
            forwarding: ForwardingClient::new(config.clone())?,
            lists: ListsClient::new(config.clone())?,
            metrics: MetricsClient::new(config.clone())?,
            organizations: OrganizationsClient::new(config.clone())?,
            smart_labels: SmartLabelsClient::new(config.clone())?,
            threads: ThreadsClient::new(config.clone())?,
        })
    }
}

pub use accounts::AccountsClient;
pub use agent::AgentClient;
pub use api_keys::ApiKeysClient;
pub use apps::AppsClient;
pub use audit_logs::AuditLogsClient;
pub use auth::AuthClient;
pub use browsers::BrowsersClient;
pub use credentials::CredentialsClient;
pub use domains::DomainsClient;
pub use drafts::DraftsClient;
pub use forwarding::ForwardingClient;
pub use inboxes::InboxesClient;
pub use lists::ListsClient;
pub use metrics::MetricsClient;
pub use organizations::OrganizationsClient;
pub use pods::PodsClient;
pub use smart_labels::SmartLabelsClient;
pub use threads::ThreadsClient;
pub use webhooks::WebhooksClient;
