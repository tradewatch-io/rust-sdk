pub use crate::prelude::*;

/// Data transfer
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct APIUsageDataTransfer {
    pub request: i64,
    pub response: i64,
}