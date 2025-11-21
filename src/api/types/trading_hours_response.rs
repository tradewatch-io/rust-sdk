pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradingHoursResponse {
    /// Market Identifier Code (ISO 10383)
    pub mic: String,
    /// Date of the trading session (YYYY-MM-DD)
    pub date: String,
    /// Day of the week
    pub day_of_week: String,
    /// Whether the market closes early on this day
    pub is_early_close: bool,
    /// Opening time for the day
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub open_time: DateTime<FixedOffset>,
    /// Closing time for the day
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub close_time: DateTime<FixedOffset>,
    /// Name of the holiday if applicable
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holiday_name: Option<String>,
}