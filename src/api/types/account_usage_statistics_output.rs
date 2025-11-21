pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AccountUsageStatisticsOutput(pub HashMap<String, serde_json::Value>);