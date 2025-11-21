pub use crate::prelude::*;

/// Query parameters for getQuote
///
/// Request type for the CommoditiesGetQuoteQueryRequest operation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CommoditiesGetQuoteQueryRequest {
    /// The symbol to get the quote for.
    pub symbol: String,
    /// The decimal precision of the result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision: Option<i64>,
}
