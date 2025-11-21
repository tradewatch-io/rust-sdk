pub use crate::prelude::*;

/// Query parameters for getMarketHolidays
///
/// Request type for the GetMarketHolidaysQueryRequest operation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GetMarketHolidaysQueryRequest {
    /// Specify comma separated list of MIC codes for which market to show data for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mic: Option<String>,
    /// Show holidays starting at this date.
    pub start: NaiveDate,
    /// Show holidays until this date.
    pub end: NaiveDate,
}
