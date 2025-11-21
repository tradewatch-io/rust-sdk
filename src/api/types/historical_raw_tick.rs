pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HistoricalRawTick {
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub time: DateTime<FixedOffset>,
    pub ask: f64,
    pub bid: f64,
    pub mid: f64,
}