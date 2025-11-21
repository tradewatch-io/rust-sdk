pub use crate::prelude::*;

/// Query parameters for convert
///
/// Request type for the CryptoConvertQueryRequest operation.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CryptoConvertQueryRequest {
    /// The amount to be converted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// The decimal precision of the result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision: Option<i64>,
}
