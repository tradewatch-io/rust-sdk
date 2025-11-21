pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct NewsOut {
    pub timestamp: i64,
    pub content: String,
    pub meta_data: NewsMetaData,
}