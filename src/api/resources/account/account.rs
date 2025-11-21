use crate::{ClientConfig, ApiError, HttpClient, RequestOptions, QueryBuilder};
use reqwest::{Method};
use crate::api::{*};

pub struct AccountClient {
    pub http_client: HttpClient,
}

impl AccountClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
    http_client: HttpClient::new(config.clone())?
})
    }

    /// Get the usage statistics of your API account
    ///
    /// # Arguments
    ///
    /// * `limit` - The number of data points to return (max 168).
    /// * `interval` - The time interval for the usage statistics.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_usage(&self, request: &GetUsageQueryRequest, options: Option<RequestOptions>) -> Result<AccountUsageStatisticsInput, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            "usage",
            None,
            QueryBuilder::new().int("limit", request.limit.clone()).serialize("interval", request.interval.clone())
            .build(),
            options,
        ).await
    }

}

