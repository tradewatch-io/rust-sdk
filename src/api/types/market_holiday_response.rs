pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct MarketHolidayResponse {
    /// Full name of the exchange
    pub exchange: String,
    /// Country flag emoji
    pub flag: String,
    /// Market Identifier Code (ISO 10383)
    pub mic: String,
    /// Date of the holiday (YYYY-MM-DD)
    pub date: String,
    /// Day of the week
    pub day_of_week: String,
    /// Whether the holiday falls on a weekend
    pub is_weekend: bool,
    /// Whether the day is a business day
    pub is_business_day: bool,
    /// Name of the holiday
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holiday_name: Option<String>,
    /// Whether the market closes early on this day
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_early_close: Option<bool>,
    /// Opening time for the day
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub open_time: Option<DateTime<FixedOffset>>,
    /// Closing time for the day
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub close_time: Option<DateTime<FixedOffset>>,
}