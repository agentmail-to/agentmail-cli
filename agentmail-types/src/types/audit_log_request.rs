pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The API request that made the change.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AuditLogRequest {
    /// ID of the request.
    #[serde(default)]
    pub request_id: String,
    /// IP address the request came from. Absent for requests made through the AgentMail
    /// console or the hosted MCP server, and when the address is not known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    /// User agent of the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
    /// Method and route of the request, with path parameters as placeholders and without the
    /// `/v0` prefix, such as `PATCH /inboxes/{inbox_id}`.
    #[serde(default)]
    pub route: String,
}

impl AuditLogRequest {
    pub fn builder() -> AuditLogRequestBuilder {
        <AuditLogRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuditLogRequestBuilder {
    request_id: Option<String>,
    ip: Option<String>,
    user_agent: Option<String>,
    route: Option<String>,
}

impl AuditLogRequestBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn ip(mut self, value: impl Into<String>) -> Self {
        self.ip = Some(value.into());
        self
    }

    pub fn user_agent(mut self, value: impl Into<String>) -> Self {
        self.user_agent = Some(value.into());
        self
    }

    pub fn route(mut self, value: impl Into<String>) -> Self {
        self.route = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AuditLogRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`request_id`](AuditLogRequestBuilder::request_id)
    /// - [`route`](AuditLogRequestBuilder::route)
    pub fn build(self) -> Result<AuditLogRequest, BuildError> {
        Ok(AuditLogRequest {
            request_id: self.request_id.ok_or_else(|| BuildError::missing_field("request_id"))?,
            ip: self.ip,
            user_agent: self.user_agent,
            route: self.route.ok_or_else(|| BuildError::missing_field("route"))?,
        })
    }
}
