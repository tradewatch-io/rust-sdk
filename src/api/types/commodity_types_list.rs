pub use crate::prelude::*;

/// A list of commodity types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CommodityTypesList {
    pub items: Vec<CommodityTypeObj>,
}