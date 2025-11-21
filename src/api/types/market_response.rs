pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct MarketResponse {
    /// Market Identifier Code (ISO 10383)
    pub mic: String,
    /// Full name of the exchange
    pub exchange: String,
    /// Exchange acronym
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acronym: Option<String>,
    /// Legal Entity Identifier
    pub lei: String,
    /// Exchange website URL
    pub url: String,
    /// City where the exchange is located
    pub city: String,
    /// Country where the exchange is located
    pub country: String,
    /// ISO 3166-1 alpha-2 country code
    pub country_code: String,
    /// Country flag emoji
    pub flag: String,
    /// Name of the primary currency used
    pub currency_name: String,
    /// ISO 4217 currency code
    pub currency_code: String,
    /// Symbol of the currency
    pub currency_symbol: String,
    /// Geographical region
    pub region: String,
    /// Timezone identifier (IANA database)
    pub timezone: String,
    /// Timezone abbreviation
    pub timezone_abbr: String,
    /// UTC offset in hours
    pub utc_offset: String,
    /// Whether Daylight Saving Time is currently observed
    pub dst: bool,
    /// Date of the previous DST transition
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_dst_transition: Option<NaiveDate>,
    /// Date of the next DST transition
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_dst_transition: Option<NaiveDate>,
    /// List of working days
    pub working_days: Vec<Weekday>,
    /// Regular trading session opening time
    pub open_time: String,
    /// Regular trading session closing time
    pub close_time: String,
    /// Trading session closing time on early close days
    #[serde(skip_serializing_if = "Option::is_none")]
    pub early_close_time: Option<String>,
}