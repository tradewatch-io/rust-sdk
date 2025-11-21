pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HistoricalOhlcResponse {
    pub symbol: String,
    pub resolution: String,
    pub items: Vec<HistoricalOhlcCandle>,
}