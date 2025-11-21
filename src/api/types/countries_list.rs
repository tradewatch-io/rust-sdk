pub use crate::prelude::*;

/// A list of Countries
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CountriesList {
    pub items: Vec<CountryObj>,
}