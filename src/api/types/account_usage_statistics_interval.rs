pub use crate::prelude::*;

/// Data interval
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AccountUsageStatisticsInterval {
    #[serde(rename = "1h")]
    Value1H,
    #[serde(rename = "1d")]
    Value1D,
}
impl fmt::Display for AccountUsageStatisticsInterval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Value1H => "1h",
            Self::Value1D => "1d",
        };
        write!(f, "{}", s)
    }
}
