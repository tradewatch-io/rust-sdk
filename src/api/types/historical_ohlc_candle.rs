pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HistoricalOhlcCandle {
    pub time: i64,
    pub open_ask: f64,
    pub high_ask: f64,
    pub low_ask: f64,
    pub close_ask: f64,
    pub open_bid: f64,
    pub high_bid: f64,
    pub low_bid: f64,
    pub close_bid: f64,
}