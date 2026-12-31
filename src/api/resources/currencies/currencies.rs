use crate::{ClientConfig, ApiError, HttpClient, RequestOptions, QueryBuilder};
use reqwest::{Method};
use crate::api::{*};

pub struct CurrenciesClient {
    pub http_client: HttpClient,
}

impl CurrenciesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
    http_client: HttpClient::new(config.clone())?
})
    }

    /// Convert one symbol to another
    ///
    /// # Arguments
    ///
    /// * `from` - The symbol you want to convert from.
    /// * `to` - The symbol you want to convert to.
    /// * `amount` - The amount to be converted.
    /// * `precision` - The decimal precision of the result.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn convert(&self, from: &String, to: &String, request: &CurrenciesConvertQueryRequest, options: Option<RequestOptions>) -> Result<Conversion, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            &format!("currencies/convert/{}/{}", from, to),
            None,
            QueryBuilder::new().float("amount", request.amount.clone()).int("precision", request.precision.clone())
            .build(),
            options,
        ).await
    }

    /// Get the last quote tick for the provided symbols.
    ///
    /// # Arguments
    ///
    /// * `symbols` - Comma separated list of symbols.
    /// * `precision` - The decimal precision of the result.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_quotes(&self, request: &CurrenciesGetQuotesQueryRequest, options: Option<RequestOptions>) -> Result<LastQuotes, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            "currencies/quotes",
            None,
            QueryBuilder::new().string("symbols", request.symbols.clone()).int("precision", request.precision.clone())
            .build(),
            options,
        ).await
    }

    /// Get the last quote tick for the provided symbol.
    ///
    /// # Arguments
    ///
    /// * `symbol` - The symbol to get the quote for.
    /// * `precision` - The decimal precision of the result.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_quote(&self, request: &CurrenciesGetQuoteQueryRequest, options: Option<RequestOptions>) -> Result<LastQuote, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            "currencies/quote",
            None,
            QueryBuilder::new().string("symbol", request.symbol.clone()).int("precision", request.precision.clone())
            .build(),
            options,
        ).await
    }

    /// Get list of available symbols
    ///
    /// # Arguments
    ///
    /// * `size` - The number of items per page.
    /// * `mode` - The mode of the response.
    /// * `type` - Type of the instrument.
    /// * `country` - Country of the instrument.
    /// * `cursor` - Cursor for the next page
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_symbols(&self, request: &CurrenciesGetSymbolsQueryRequest, options: Option<RequestOptions>) -> Result<CursorPageTCustomizedSymbolsOutFull, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            "currencies/symbols",
            None,
            QueryBuilder::new().int("size", request.size.clone()).string("mode", request.mode.clone()).string("type", request.r#type.clone()).string("country", request.country.clone()).string("cursor", request.cursor.clone())
            .build(),
            options,
        ).await
    }

    /// Get recent currencies insights.
    ///
    /// # Arguments
    ///
    /// * `cursor` - Cursor for the next page
    /// * `size` - The number of items per page.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_insights(&self, request: &CurrenciesGetInsightsQueryRequest, options: Option<RequestOptions>) -> Result<CursorPageTCustomizedNewsOut, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            "currencies/insights",
            None,
            QueryBuilder::new().string("cursor", request.cursor.clone()).int("size", request.size.clone())
            .build(),
            options,
        ).await
    }

    /// Get historical OHLC candles for a symbol in a selected resolution and time range.
    ///
    /// # Arguments
    ///
    /// * `resolution` - Resolution in seconds.
    /// * `start` - Unix timestamp (inclusive).
    /// * `end` - Unix timestamp (exclusive).
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_historical_ohlc(&self, symbol: &String, request: &CurrenciesGetHistoricalOhlcQueryRequest, options: Option<RequestOptions>) -> Result<HistoricalOhlcResponse, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            &format!("currencies/{}/ohlc", symbol),
            None,
            QueryBuilder::new().serialize("resolution", Some(request.resolution.clone())).int("start", request.start.clone()).int("end", request.end.clone())
            .build(),
            options,
        ).await
    }

    /// Get raw historical ticks for a symbol in a selected time range using cursor pagination.
    ///
    /// # Arguments
    ///
    /// * `start` - Unix timestamp (inclusive).
    /// * `end` - Unix timestamp (exclusive).
    /// * `cursor` - Cursor for the next page
    /// * `limit` - The number of ticks per page.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_historical_ticks(&self, symbol: &String, request: &CurrenciesGetHistoricalTicksQueryRequest, options: Option<RequestOptions>) -> Result<CursorPageTCustomizedHistoricalRawTick, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            &format!("currencies/{}/ticks", symbol),
            None,
            QueryBuilder::new().int("start", request.start.clone()).int("end", request.end.clone()).string("cursor", request.cursor.clone()).int("limit", request.limit.clone())
            .build(),
            options,
        ).await
    }

}

