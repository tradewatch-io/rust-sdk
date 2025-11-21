pub use crate::prelude::*;

/// Query parameters for getInsights
///
/// Request type for the CommoditiesGetInsightsQueryRequest operation.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CommoditiesGetInsightsQueryRequest {
    /// Cursor for the next page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// The number of items per page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}
