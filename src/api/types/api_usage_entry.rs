pub use crate::prelude::*;

/// Usage history entry
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct APIUsageEntry {
    pub requests: i64,
    pub data: APIUsageDataTransfer,
}