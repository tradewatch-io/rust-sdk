pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CommodityTypeObj {
    /// Commodity type name
    pub symbol: String,
}