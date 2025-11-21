pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConversionInfo {
    pub timestamp: i64,
    pub rate: f64,
}