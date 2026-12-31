pub use crate::prelude::*;

/// Query parameters for getHistoricalTicks
///
/// Request type for the CommoditiesGetHistoricalTicksQueryRequest operation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CommoditiesGetHistoricalTicksQueryRequest {
    /// Unix timestamp (inclusive).
    pub start: i64,
    /// Unix timestamp (exclusive).
    pub end: i64,
    /// Cursor for the next page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// The number of ticks per page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}
