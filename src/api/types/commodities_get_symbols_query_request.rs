pub use crate::prelude::*;

/// Query parameters for getSymbols
///
/// Request type for the CommoditiesGetSymbolsQueryRequest operation.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CommoditiesGetSymbolsQueryRequest {
    /// The number of items per page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
    /// The mode of the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// Type of the instrument.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Country of the instrument.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Cursor for the next page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}
