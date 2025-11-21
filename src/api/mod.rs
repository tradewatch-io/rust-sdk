//! API client and types for the tradewatch.io
//!
//! This module contains all the API definitions including request/response types
//! and client implementations for interacting with the API.
//!
//! ## Modules
//!
//! - [`resources`] - Service clients and endpoints
//! - [`types`] - Request, response, and model types

pub mod resources;
pub mod types;

pub use resources::{AccountClient, CurrenciesClient, CryptoClient, IndicesClient, StocksClient, CommoditiesClient, APIClient};
pub use types::{*};

