pub use crate::prelude::*;

/// A cryptocurrency exchange
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CryptoExchangeItem {
    /// Exchange identifier (e.g. binance, coinbase-pro).
    pub id: String,
    /// Exchange name (e.g. Binance, Coinbase Pro).
    pub name: String,
    /// The year the exchange was established
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year_established: Option<Option<i64>>,
    /// The country where the exchange is based.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// The exchange's official website URL.
    pub website: String,
}