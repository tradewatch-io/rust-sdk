pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LastQuotes {
    pub items: Vec<LastQuote>,
}