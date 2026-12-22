pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for search
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PodsSearchQueryRequest {
    #[serde(default)]
    pub q: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<Limit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<PageToken>,
}

impl PodsSearchQueryRequest {
    pub fn builder() -> PodsSearchQueryRequestBuilder {
        <PodsSearchQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PodsSearchQueryRequestBuilder {
    q: Option<String>,
    limit: Option<Limit>,
    page_token: Option<PageToken>,
}

impl PodsSearchQueryRequestBuilder {
    pub fn q(mut self, value: impl Into<String>) -> Self {
        self.q = Some(value.into());
        self
    }

    pub fn limit(mut self, value: Limit) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn page_token(mut self, value: PageToken) -> Self {
        self.page_token = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PodsSearchQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`q`](PodsSearchQueryRequestBuilder::q)
    pub fn build(self) -> Result<PodsSearchQueryRequest, BuildError> {
        Ok(PodsSearchQueryRequest {
            q: self.q.ok_or_else(|| BuildError::missing_field("q"))?,
            limit: self.limit,
            page_token: self.page_token,
        })
    }
}

