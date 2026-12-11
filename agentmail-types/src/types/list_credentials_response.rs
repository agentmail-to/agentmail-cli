pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListCredentialsResponse {
    #[serde(default)]
    pub count: Count,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<Limit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_token: Option<PageToken>,
    #[serde(default)]
    pub credentials: Vec<CredentialItem>,
}

impl ListCredentialsResponse {
    pub fn builder() -> ListCredentialsResponseBuilder {
        <ListCredentialsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListCredentialsResponseBuilder {
    count: Option<Count>,
    limit: Option<Limit>,
    next_page_token: Option<PageToken>,
    credentials: Option<Vec<CredentialItem>>,
}

impl ListCredentialsResponseBuilder {
    pub fn count(mut self, value: Count) -> Self {
        self.count = Some(value);
        self
    }

    pub fn limit(mut self, value: Limit) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn next_page_token(mut self, value: PageToken) -> Self {
        self.next_page_token = Some(value);
        self
    }

    pub fn credentials(mut self, value: Vec<CredentialItem>) -> Self {
        self.credentials = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListCredentialsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`count`](ListCredentialsResponseBuilder::count)
    /// - [`credentials`](ListCredentialsResponseBuilder::credentials)
    pub fn build(self) -> Result<ListCredentialsResponse, BuildError> {
        Ok(ListCredentialsResponse {
            count: self.count.ok_or_else(|| BuildError::missing_field("count"))?,
            limit: self.limit,
            next_page_token: self.next_page_token,
            credentials: self.credentials.ok_or_else(|| BuildError::missing_field("credentials"))?,
        })
    }
}
