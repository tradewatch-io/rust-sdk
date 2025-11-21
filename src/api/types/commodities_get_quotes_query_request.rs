pub use crate::prelude::*;

/// Query parameters for getQuotes
///
/// Request type for the CommoditiesGetQuotesQueryRequest operation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CommoditiesGetQuotesQueryRequest {
    /// Comma separated list of symbols.
    pub symbols: String,
    /// The decimal precision of the result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision: Option<i64>,
}
