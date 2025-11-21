//! Service clients and API endpoints
//!
//! This module contains client implementations for:
//!
//! - **account**
//! - **currencies**
//! - **crypto**
//! - **indices**
//! - **stocks**
//! - **commodities**

use crate::{ClientConfig, ApiError};

pub mod account;
pub mod currencies;
pub mod crypto;
pub mod indices;
pub mod stocks;
pub mod commodities;
pub struct APIClient {
    pub config: ClientConfig,
    pub account: AccountClient,
    pub currencies: CurrenciesClient,
    pub crypto: CryptoClient,
    pub indices: IndicesClient,
    pub stocks: StocksClient,
    pub commodities: CommoditiesClient,
}

impl APIClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            config: config.clone(),
            account: AccountClient::new(config.clone())?,
            currencies: CurrenciesClient::new(config.clone())?,
            crypto: CryptoClient::new(config.clone())?,
            indices: IndicesClient::new(config.clone())?,
            stocks: StocksClient::new(config.clone())?,
            commodities: CommoditiesClient::new(config.clone())?
        })
    }

}

pub use account::AccountClient;
pub use currencies::CurrenciesClient;
pub use crypto::CryptoClient;
pub use indices::IndicesClient;
pub use stocks::StocksClient;
pub use commodities::CommoditiesClient;
