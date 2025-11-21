pub use crate::prelude::*;

/// Query parameters for getUsage
///
/// Request type for the GetUsageQueryRequest operation.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetUsageQueryRequest {
    /// The number of data points to return (max 168).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// The time interval for the usage statistics.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<AccountUsageStatisticsInterval>,
}
