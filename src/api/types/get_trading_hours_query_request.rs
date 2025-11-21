pub use crate::prelude::*;

/// Query parameters for getTradingHours
///
/// Request type for the GetTradingHoursQueryRequest operation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GetTradingHoursQueryRequest {
    /// Optional list of comma separated MIC codes for which market to show data for. All market will be included if MIC code is not specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mic: Option<String>,
    /// Show holidays starting at this date.
    pub start: NaiveDate,
    /// Show holidays until this date.
    pub end: NaiveDate,
}
