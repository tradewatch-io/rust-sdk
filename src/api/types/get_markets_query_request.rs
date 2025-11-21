pub use crate::prelude::*;

/// Query parameters for getMarkets
///
/// Request type for the GetMarketsQueryRequest operation.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetMarketsQueryRequest {
    /// Optional list of comma separated MIC codes for which market to show data for. All market will be included if MIC code is not specified.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mic: Option<String>,
}
