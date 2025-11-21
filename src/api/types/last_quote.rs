pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LastQuote {
    /// Symbol name
    pub symbol: String,
    /// The ask price.
    pub ask: f64,
    /// The bid price.
    pub bid: f64,
    /// The mid price.
    pub mid: f64,
    pub timestamp: i64,
}