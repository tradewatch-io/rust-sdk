pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct MarketStatusResponse {
    pub mic: String,
    pub day_of_week: String,
    pub is_weekend: bool,
    pub is_business_day: bool,
    pub status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_early_close: Option<bool>,
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub local_time: DateTime<FixedOffset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub open_time: Option<DateTime<FixedOffset>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub close_time: Option<DateTime<FixedOffset>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holiday_name: Option<Option<String>>,
}