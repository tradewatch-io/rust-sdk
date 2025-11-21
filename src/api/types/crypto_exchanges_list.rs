pub use crate::prelude::*;

/// A list of cryptocurrency exchanges
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CryptoExchangesList {
    pub items: Vec<CryptoExchangeItem>,
}