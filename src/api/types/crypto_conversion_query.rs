pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CryptoConversionQuery {
    /// The symbol you want to convert from.
    pub from: String,
    /// The symbol you want to convert to.
    pub to: String,
    /// The amount to be converted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// The decimal precision of the result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision: Option<i64>,
}