use crate::{ClientConfig, ApiError, HttpClient, RequestOptions, QueryBuilder};
use reqwest::{Method};
use crate::api::{*};

pub struct StocksClient {
    pub http_client: HttpClient,
}

impl StocksClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
    http_client: HttpClient::new(config.clone())?
})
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
    pub async fn get_quotes(&self, request: &StocksGetQuotesQueryRequest, options: Option<RequestOptions>) -> Result<LastQuotes, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            "stocks/quotes",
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
    pub async fn get_quote(&self, request: &StocksGetQuoteQueryRequest, options: Option<RequestOptions>) -> Result<LastQuote, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            "stocks/quote",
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
    pub async fn get_symbols(&self, request: &StocksGetSymbolsQueryRequest, options: Option<RequestOptions>) -> Result<CursorPageTCustomizedSymbolsOutFullStocks, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            "stocks/symbols",
            None,
            QueryBuilder::new().int("size", request.size.clone()).string("mode", request.mode.clone()).string("type", request.r#type.clone()).string("country", request.country.clone()).string("cursor", request.cursor.clone())
            .build(),
            options,
        ).await
    }

    /// Get recent stocks insights.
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
    pub async fn get_insights(&self, request: &StocksGetInsightsQueryRequest, options: Option<RequestOptions>) -> Result<CursorPageTCustomizedNewsOut, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            "stocks/insights",
            None,
            QueryBuilder::new().string("cursor", request.cursor.clone()).int("size", request.size.clone())
            .build(),
            options,
        ).await
    }

    /// Get list of available countries
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn stock_get_countries(&self, options: Option<RequestOptions>) -> Result<CountriesList, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            "stocks/countries",
            None,
            None,
            options,
        ).await
    }

    /// Get details about the markets available in this API.
    ///
    /// # Arguments
    ///
    /// * `mic` - Optional list of comma separated MIC codes for which market to show data for. All market will be included if MIC code is not specified.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_markets(&self, request: &GetMarketsQueryRequest, options: Option<RequestOptions>) -> Result<Vec<MarketResponse>, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            "stocks/markets",
            None,
            QueryBuilder::new().string("mic", request.mic.clone())
            .build(),
            options,
        ).await
    }

    /// Get the current status (open or closed) of a market. It takes holidays and half-days into account but does not factor in circuit breakers or halts.
    ///
    /// # Arguments
    ///
    /// * `mic` - Optional list of comma separated MIC codes for which market to show data for. All market will be included if MIC code is not specified.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_market_status(&self, request: &GetMarketStatusQueryRequest, options: Option<RequestOptions>) -> Result<Vec<MarketStatusResponse>, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            "stocks/markets/status",
            None,
            QueryBuilder::new().string("mic", request.mic.clone())
            .build(),
            options,
        ).await
    }

    /// Get trading hours. It takes half-days into account.
    ///
    /// # Arguments
    ///
    /// * `mic` - Optional list of comma separated MIC codes for which market to show data for. All market will be included if MIC code is not specified.
    /// * `start` - Show holidays starting at this date.
    /// * `end` - Show holidays until this date.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_trading_hours(&self, request: &GetTradingHoursQueryRequest, options: Option<RequestOptions>) -> Result<Vec<TradingHoursResponse>, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            "stocks/markets/hours",
            None,
            QueryBuilder::new().string("mic", request.mic.clone()).date("start", request.start.clone()).date("end", request.end.clone())
            .build(),
            options,
        ).await
    }

    /// Get market holidays. It takes half-days into account.
    ///
    /// # Arguments
    ///
    /// * `mic` - Specify comma separated list of MIC codes for which market to show data for.
    /// * `start` - Show holidays starting at this date.
    /// * `end` - Show holidays until this date.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_market_holidays(&self, request: &GetMarketHolidaysQueryRequest, options: Option<RequestOptions>) -> Result<Vec<MarketHolidayResponse>, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            "stocks/markets/holidays",
            None,
            QueryBuilder::new().string("mic", request.mic.clone()).date("start", request.start.clone()).date("end", request.end.clone())
            .build(),
            options,
        ).await
    }

    pub async fn get_stock_data(&self, symbol: &String, options: Option<RequestOptions>) -> Result<StockDataFlatResponse, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            &format!("stocks/{}", symbol),
            None,
            None,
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
    pub async fn get_historical_ohlc(&self, symbol: &String, request: &StocksGetHistoricalOhlcQueryRequest, options: Option<RequestOptions>) -> Result<HistoricalOhlcResponse, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            &format!("stocks/{}/ohlc", symbol),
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
    pub async fn get_historical_ticks(&self, symbol: &String, request: &StocksGetHistoricalTicksQueryRequest, options: Option<RequestOptions>) -> Result<CursorPageTCustomizedHistoricalRawTick, ApiError> {
        self.http_client.execute_request(
            Method::GET,
            &format!("stocks/{}/ticks", symbol),
            None,
            QueryBuilder::new().int("start", request.start.clone()).int("end", request.end.clone()).string("cursor", request.cursor.clone()).int("limit", request.limit.clone())
            .build(),
            options,
        ).await
    }

}

