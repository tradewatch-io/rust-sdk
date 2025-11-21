pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CryptoConversion {
    pub info: ConversionInfo,
    pub query: CryptoConversionQuery,
    pub result: f64,
}