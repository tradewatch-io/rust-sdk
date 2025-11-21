pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SymbolsOutFull {
    /// The unique symbol of the financial instrument (e.g. AAPL, BTCUSD, etc.).
    pub symbol: String,
    /// The full name of the financial instrument.
    pub name: String,
}