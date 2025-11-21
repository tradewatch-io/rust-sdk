pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Conversion {
    pub info: ConversionInfo,
    pub query: ConversionQuery,
    pub result: f64,
}