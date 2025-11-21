pub use crate::prelude::*;

/// Query parameters for getHistoricalOhlc
///
/// Request type for the GetHistoricalOhlcQueryRequest operation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GetHistoricalOhlcQueryRequest {
    /// Resolution in seconds.
    pub resolution: HistoricalDataResolution,
    /// Unix timestamp (inclusive).
    pub start: i64,
    /// Unix timestamp (exclusive).
    pub end: i64,
}
