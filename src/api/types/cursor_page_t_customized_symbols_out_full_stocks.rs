pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CursorPageTCustomizedSymbolsOutFullStocks {
    pub items: Vec<SymbolsOutFullStocks>,
    /// Total items
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<Option<i64>>,
    /// Cursor to refetch the current page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_page: Option<Option<String>>,
    /// Cursor to refetch the current page starting from the last item
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_page_backwards: Option<Option<String>>,
    /// Cursor for the previous page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_page: Option<Option<String>>,
    /// Cursor for the next page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page: Option<Option<String>>,
}