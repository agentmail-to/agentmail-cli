pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PodsDomainsListQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<Limit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<PageToken>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ascending: Option<Ascending>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_organization: Option<IncludeOrganization>,
}

impl PodsDomainsListQueryRequest {
    pub fn builder() -> PodsDomainsListQueryRequestBuilder {
        <PodsDomainsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PodsDomainsListQueryRequestBuilder {
    limit: Option<Limit>,
    page_token: Option<PageToken>,
    ascending: Option<Ascending>,
    include_organization: Option<IncludeOrganization>,
}

impl PodsDomainsListQueryRequestBuilder {
    pub fn limit(mut self, value: Limit) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn page_token(mut self, value: PageToken) -> Self {
        self.page_token = Some(value);
        self
    }

    pub fn ascending(mut self, value: Ascending) -> Self {
        self.ascending = Some(value);
        self
    }

    pub fn include_organization(mut self, value: IncludeOrganization) -> Self {
        self.include_organization = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PodsDomainsListQueryRequest`].
    pub fn build(self) -> Result<PodsDomainsListQueryRequest, BuildError> {
        Ok(PodsDomainsListQueryRequest {
            limit: self.limit,
            page_token: self.page_token,
            ascending: self.ascending,
            include_organization: self.include_organization,
        })
    }
}

