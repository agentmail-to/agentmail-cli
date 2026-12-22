pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UpdateBrowserRequest {
    pub status: UpdateBrowserStatus,
}

impl UpdateBrowserRequest {
    pub fn builder() -> UpdateBrowserRequestBuilder {
        <UpdateBrowserRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateBrowserRequestBuilder {
    status: Option<UpdateBrowserStatus>,
}

impl UpdateBrowserRequestBuilder {
    pub fn status(mut self, value: UpdateBrowserStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateBrowserRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](UpdateBrowserRequestBuilder::status)
    pub fn build(self) -> Result<UpdateBrowserRequest, BuildError> {
        Ok(UpdateBrowserRequest {
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
