pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AccountUsageStatisticsInput(pub HashMap<String, serde_json::Value>);