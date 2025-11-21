pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct StockDataFlatResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<Option<String>>,
}