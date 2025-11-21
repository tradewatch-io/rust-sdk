pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum HistoricalDataResolution {
    #[serde(rename = "5")]
    Value5,
    #[serde(rename = "10")]
    Value10,
    #[serde(rename = "30")]
    Value30,
    #[serde(rename = "60")]
    Value60,
    #[serde(rename = "600")]
    Value600,
    #[serde(rename = "1800")]
    Value1800,
    #[serde(rename = "3600")]
    Value3600,
    #[serde(rename = "14400")]
    Value14400,
    #[serde(rename = "43200")]
    Value43200,
    #[serde(rename = "86400")]
    Value86400,
}
impl fmt::Display for HistoricalDataResolution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Value5 => "5",
            Self::Value10 => "10",
            Self::Value30 => "30",
            Self::Value60 => "60",
            Self::Value600 => "600",
            Self::Value1800 => "1800",
            Self::Value3600 => "3600",
            Self::Value14400 => "14400",
            Self::Value43200 => "43200",
            Self::Value86400 => "86400",
        };
        write!(f, "{}", s)
    }
}
