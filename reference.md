# Reference
## account
<details><summary><code>client.account.<a href="/src/api/resources/account/client.rs">get_usage</a>(limit: Option&lt;Option&lt;i64&gt;&gt;, interval: Option&lt;Option&lt;AccountUsageStatisticsInterval&gt;&gt;) -> Result&lt;AccountUsageStatisticsInput, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get the usage statistics of your API account
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .account
        .get_usage(
            &GetUsageQueryRequest {
                limit: None,
                interval: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**limit:** `Option<i64>` — The number of data points to return (max 168).
    
</dd>
</dl>

<dl>
<dd>

**interval:** `Option<AccountUsageStatisticsInterval>` — The time interval for the usage statistics.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## currencies
<details><summary><code>client.currencies.<a href="/src/api/resources/currencies/client.rs">convert</a>(from: String, to: String, amount: Option&lt;Option&lt;f64&gt;&gt;, precision: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;Conversion, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Convert one symbol to another
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .currencies
        .convert(
            &"EUR".to_string(),
            &"USD".to_string(),
            &CurrenciesConvertQueryRequest {
                amount: Some(1000.0),
                precision: Some(2),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**from:** `String` — The symbol you want to convert from.
    
</dd>
</dl>

<dl>
<dd>

**to:** `String` — The symbol you want to convert to.
    
</dd>
</dl>

<dl>
<dd>

**amount:** `Option<f64>` — The amount to be converted.
    
</dd>
</dl>

<dl>
<dd>

**precision:** `Option<i64>` — The decimal precision of the result.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.currencies.<a href="/src/api/resources/currencies/client.rs">get_quotes</a>(symbols: Option&lt;String&gt;, precision: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;LastQuotes, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get the last quote tick for the provided symbols.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .currencies
        .get_quotes(
            &CurrenciesGetQuotesQueryRequest {
                symbols: "EURUSD,GBPUSD".to_string(),
                precision: Some(4),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbols:** `String` — Comma separated list of symbols.
    
</dd>
</dl>

<dl>
<dd>

**precision:** `Option<i64>` — The decimal precision of the result.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.currencies.<a href="/src/api/resources/currencies/client.rs">get_quote</a>(symbol: Option&lt;String&gt;, precision: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;LastQuote, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get the last quote tick for the provided symbol.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .currencies
        .get_quote(
            &CurrenciesGetQuoteQueryRequest {
                symbol: "EURUSD".to_string(),
                precision: Some(4),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbol:** `String` — The symbol to get the quote for.
    
</dd>
</dl>

<dl>
<dd>

**precision:** `Option<i64>` — The decimal precision of the result.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.currencies.<a href="/src/api/resources/currencies/client.rs">get_symbols</a>(size: Option&lt;Option&lt;i64&gt;&gt;, mode: Option&lt;Option&lt;String&gt;&gt;, type: Option&lt;Option&lt;String&gt;&gt;, country: Option&lt;Option&lt;String&gt;&gt;, cursor: Option&lt;Option&lt;String&gt;&gt;) -> Result&lt;CursorPageTCustomizedSymbolsOutFull, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get list of available symbols
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .currencies
        .get_symbols(
            &CurrenciesGetSymbolsQueryRequest {
                size: None,
                mode: None,
                r#type: None,
                country: None,
                cursor: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**size:** `Option<i64>` — The number of items per page.
    
</dd>
</dl>

<dl>
<dd>

**mode:** `Option<String>` — The mode of the response.
    
</dd>
</dl>

<dl>
<dd>

**type:** `Option<String>` — Type of the instrument.
    
</dd>
</dl>

<dl>
<dd>

**country:** `Option<String>` — Country of the instrument.
    
</dd>
</dl>

<dl>
<dd>

**cursor:** `Option<String>` — Cursor for the next page
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.currencies.<a href="/src/api/resources/currencies/client.rs">get_insights</a>(cursor: Option&lt;Option&lt;String&gt;&gt;, size: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;CursorPageTCustomizedNewsOut, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get recent currencies insights.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .currencies
        .get_insights(
            &CurrenciesGetInsightsQueryRequest {
                cursor: None,
                size: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**cursor:** `Option<String>` — Cursor for the next page
    
</dd>
</dl>

<dl>
<dd>

**size:** `Option<i64>` — The number of items per page.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.currencies.<a href="/src/api/resources/currencies/client.rs">get_historical_ohlc</a>(symbol: String, resolution: Option&lt;HistoricalDataResolution&gt;, start: Option&lt;i64&gt;, end: Option&lt;i64&gt;) -> Result&lt;HistoricalOhlcResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get historical OHLC candles for a symbol in a selected resolution and time range.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .currencies
        .get_historical_ohlc(
            &"EURUSD".to_string(),
            &CurrenciesGetHistoricalOhlcQueryRequest {
                resolution: HistoricalDataResolution::Value86400,
                start: 1797206400,
                end: 1797552000,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbol:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**resolution:** `HistoricalDataResolution` — Resolution in seconds.
    
</dd>
</dl>

<dl>
<dd>

**start:** `i64` — Unix timestamp (inclusive).
    
</dd>
</dl>

<dl>
<dd>

**end:** `i64` — Unix timestamp (exclusive).
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.currencies.<a href="/src/api/resources/currencies/client.rs">get_historical_ticks</a>(symbol: String, start: Option&lt;i64&gt;, end: Option&lt;i64&gt;, cursor: Option&lt;Option&lt;String&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;CursorPageTCustomizedHistoricalRawTick, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get raw historical ticks for a symbol in a selected time range using cursor pagination.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .currencies
        .get_historical_ticks(
            &"EURUSD".to_string(),
            &CurrenciesGetHistoricalTicksQueryRequest {
                start: 1797345000,
                end: 1797345060,
                cursor: None,
                limit: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbol:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**start:** `i64` — Unix timestamp (inclusive).
    
</dd>
</dl>

<dl>
<dd>

**end:** `i64` — Unix timestamp (exclusive).
    
</dd>
</dl>

<dl>
<dd>

**cursor:** `Option<String>` — Cursor for the next page
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` — The number of ticks per page.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## crypto
<details><summary><code>client.crypto.<a href="/src/api/resources/crypto/client.rs">convert</a>(from: String, to: String, amount: Option&lt;Option&lt;f64&gt;&gt;, precision: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;CryptoConversion, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Convert one symbol to another
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .crypto
        .convert(
            &"from".to_string(),
            &"to".to_string(),
            &CryptoConvertQueryRequest {
                amount: None,
                precision: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**from:** `String` — The symbol you want to convert from.
    
</dd>
</dl>

<dl>
<dd>

**to:** `String` — The symbol you want to convert to.
    
</dd>
</dl>

<dl>
<dd>

**amount:** `Option<f64>` — The amount to be converted.
    
</dd>
</dl>

<dl>
<dd>

**precision:** `Option<i64>` — The decimal precision of the result.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.crypto.<a href="/src/api/resources/crypto/client.rs">get_exchanges</a>() -> Result&lt;CryptoExchangesList, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get list of available cryptocurrency exchanges
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client.crypto.get_exchanges(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.crypto.<a href="/src/api/resources/crypto/client.rs">get_quotes</a>(symbols: Option&lt;String&gt;, precision: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;LastQuotes, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get the last quote tick for the provided symbols.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .crypto
        .get_quotes(
            &CryptoGetQuotesQueryRequest {
                symbols: "BTCUSD,SOLUSD".to_string(),
                precision: Some(2),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbols:** `String` — Comma separated list of symbols.
    
</dd>
</dl>

<dl>
<dd>

**precision:** `Option<i64>` — The decimal precision of the result.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.crypto.<a href="/src/api/resources/crypto/client.rs">get_quote</a>(symbol: Option&lt;String&gt;, precision: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;LastQuote, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get the last quote tick for the provided symbol.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .crypto
        .get_quote(
            &CryptoGetQuoteQueryRequest {
                symbol: "BTCUSD".to_string(),
                precision: Some(2),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbol:** `String` — The symbol to get the quote for.
    
</dd>
</dl>

<dl>
<dd>

**precision:** `Option<i64>` — The decimal precision of the result.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.crypto.<a href="/src/api/resources/crypto/client.rs">get_symbols</a>(size: Option&lt;Option&lt;i64&gt;&gt;, mode: Option&lt;Option&lt;String&gt;&gt;, type: Option&lt;Option&lt;String&gt;&gt;, country: Option&lt;Option&lt;String&gt;&gt;, cursor: Option&lt;Option&lt;String&gt;&gt;) -> Result&lt;CursorPageTCustomizedSymbolsOutFull, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get list of available symbols
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .crypto
        .get_symbols(
            &CryptoGetSymbolsQueryRequest {
                size: None,
                mode: None,
                r#type: None,
                country: None,
                cursor: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**size:** `Option<i64>` — The number of items per page.
    
</dd>
</dl>

<dl>
<dd>

**mode:** `Option<String>` — The mode of the response.
    
</dd>
</dl>

<dl>
<dd>

**type:** `Option<String>` — Type of the instrument.
    
</dd>
</dl>

<dl>
<dd>

**country:** `Option<String>` — Country of the instrument.
    
</dd>
</dl>

<dl>
<dd>

**cursor:** `Option<String>` — Cursor for the next page
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.crypto.<a href="/src/api/resources/crypto/client.rs">get_insights</a>(cursor: Option&lt;Option&lt;String&gt;&gt;, size: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;CursorPageTCustomizedNewsOut, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get recent crypto insights.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .crypto
        .get_insights(
            &CryptoGetInsightsQueryRequest {
                cursor: None,
                size: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**cursor:** `Option<String>` — Cursor for the next page
    
</dd>
</dl>

<dl>
<dd>

**size:** `Option<i64>` — The number of items per page.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.crypto.<a href="/src/api/resources/crypto/client.rs">get_historical_ohlc</a>(symbol: String, resolution: Option&lt;HistoricalDataResolution&gt;, start: Option&lt;i64&gt;, end: Option&lt;i64&gt;) -> Result&lt;HistoricalOhlcResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get historical OHLC candles for a symbol in a selected resolution and time range.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .crypto
        .get_historical_ohlc(
            &"BTCUSD".to_string(),
            &CryptoGetHistoricalOhlcQueryRequest {
                resolution: HistoricalDataResolution::Value86400,
                start: 1797206400,
                end: 1797552000,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbol:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**resolution:** `HistoricalDataResolution` — Resolution in seconds.
    
</dd>
</dl>

<dl>
<dd>

**start:** `i64` — Unix timestamp (inclusive).
    
</dd>
</dl>

<dl>
<dd>

**end:** `i64` — Unix timestamp (exclusive).
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.crypto.<a href="/src/api/resources/crypto/client.rs">get_historical_ticks</a>(symbol: String, start: Option&lt;i64&gt;, end: Option&lt;i64&gt;, cursor: Option&lt;Option&lt;String&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;CursorPageTCustomizedHistoricalRawTick, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get raw historical ticks for a symbol in a selected time range using cursor pagination.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .crypto
        .get_historical_ticks(
            &"BTCUSD".to_string(),
            &CryptoGetHistoricalTicksQueryRequest {
                start: 1797345000,
                end: 1797345060,
                cursor: None,
                limit: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbol:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**start:** `i64` — Unix timestamp (inclusive).
    
</dd>
</dl>

<dl>
<dd>

**end:** `i64` — Unix timestamp (exclusive).
    
</dd>
</dl>

<dl>
<dd>

**cursor:** `Option<String>` — Cursor for the next page
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` — The number of ticks per page.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## indices
<details><summary><code>client.indices.<a href="/src/api/resources/indices/client.rs">get_quotes</a>(symbols: Option&lt;String&gt;, precision: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;LastQuotes, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get the last quote tick for the provided symbols.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .indices
        .get_quotes(
            &IndicesGetQuotesQueryRequest {
                symbols: "SP500,NAS100".to_string(),
                precision: Some(2),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbols:** `String` — Comma separated list of symbols.
    
</dd>
</dl>

<dl>
<dd>

**precision:** `Option<i64>` — The decimal precision of the result.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.indices.<a href="/src/api/resources/indices/client.rs">get_quote</a>(symbol: Option&lt;String&gt;, precision: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;LastQuote, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get the last quote tick for the provided symbol.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .indices
        .get_quote(
            &IndicesGetQuoteQueryRequest {
                symbol: "SP500".to_string(),
                precision: Some(2),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbol:** `String` — The symbol to get the quote for.
    
</dd>
</dl>

<dl>
<dd>

**precision:** `Option<i64>` — The decimal precision of the result.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.indices.<a href="/src/api/resources/indices/client.rs">get_symbols</a>(size: Option&lt;Option&lt;i64&gt;&gt;, mode: Option&lt;Option&lt;String&gt;&gt;, type: Option&lt;Option&lt;String&gt;&gt;, country: Option&lt;Option&lt;String&gt;&gt;, cursor: Option&lt;Option&lt;String&gt;&gt;) -> Result&lt;CursorPageTCustomizedSymbolsOutFull, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get list of available symbols
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .indices
        .get_symbols(
            &IndicesGetSymbolsQueryRequest {
                size: None,
                mode: None,
                r#type: None,
                country: None,
                cursor: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**size:** `Option<i64>` — The number of items per page.
    
</dd>
</dl>

<dl>
<dd>

**mode:** `Option<String>` — The mode of the response.
    
</dd>
</dl>

<dl>
<dd>

**type:** `Option<String>` — Type of the instrument.
    
</dd>
</dl>

<dl>
<dd>

**country:** `Option<String>` — Country of the instrument.
    
</dd>
</dl>

<dl>
<dd>

**cursor:** `Option<String>` — Cursor for the next page
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.indices.<a href="/src/api/resources/indices/client.rs">get_insights</a>(cursor: Option&lt;Option&lt;String&gt;&gt;, size: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;CursorPageTCustomizedNewsOut, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get recent indices insights.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .indices
        .get_insights(
            &IndicesGetInsightsQueryRequest {
                cursor: None,
                size: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**cursor:** `Option<String>` — Cursor for the next page
    
</dd>
</dl>

<dl>
<dd>

**size:** `Option<i64>` — The number of items per page.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.indices.<a href="/src/api/resources/indices/client.rs">get_historical_ohlc</a>(symbol: String, resolution: Option&lt;HistoricalDataResolution&gt;, start: Option&lt;i64&gt;, end: Option&lt;i64&gt;) -> Result&lt;HistoricalOhlcResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get historical OHLC candles for a symbol in a selected resolution and time range.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .indices
        .get_historical_ohlc(
            &"SP500".to_string(),
            &IndicesGetHistoricalOhlcQueryRequest {
                resolution: HistoricalDataResolution::Value86400,
                start: 1797206400,
                end: 1797552000,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbol:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**resolution:** `HistoricalDataResolution` — Resolution in seconds.
    
</dd>
</dl>

<dl>
<dd>

**start:** `i64` — Unix timestamp (inclusive).
    
</dd>
</dl>

<dl>
<dd>

**end:** `i64` — Unix timestamp (exclusive).
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.indices.<a href="/src/api/resources/indices/client.rs">get_historical_ticks</a>(symbol: String, start: Option&lt;i64&gt;, end: Option&lt;i64&gt;, cursor: Option&lt;Option&lt;String&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;CursorPageTCustomizedHistoricalRawTick, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get raw historical ticks for a symbol in a selected time range using cursor pagination.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .indices
        .get_historical_ticks(
            &"SP500".to_string(),
            &IndicesGetHistoricalTicksQueryRequest {
                start: 1797345000,
                end: 1797345060,
                cursor: None,
                limit: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbol:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**start:** `i64` — Unix timestamp (inclusive).
    
</dd>
</dl>

<dl>
<dd>

**end:** `i64` — Unix timestamp (exclusive).
    
</dd>
</dl>

<dl>
<dd>

**cursor:** `Option<String>` — Cursor for the next page
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` — The number of ticks per page.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## stocks
<details><summary><code>client.stocks.<a href="/src/api/resources/stocks/client.rs">get_quotes</a>(symbols: Option&lt;String&gt;, precision: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;LastQuotes, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get the last quote tick for the provided symbols.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .stocks
        .get_quotes(
            &StocksGetQuotesQueryRequest {
                symbols: "AAPL,MSFT".to_string(),
                precision: Some(2),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbols:** `String` — Comma separated list of symbols.
    
</dd>
</dl>

<dl>
<dd>

**precision:** `Option<i64>` — The decimal precision of the result.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.stocks.<a href="/src/api/resources/stocks/client.rs">get_quote</a>(symbol: Option&lt;String&gt;, precision: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;LastQuote, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get the last quote tick for the provided symbol.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .stocks
        .get_quote(
            &StocksGetQuoteQueryRequest {
                symbol: "AAPL".to_string(),
                precision: Some(2),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbol:** `String` — The symbol to get the quote for.
    
</dd>
</dl>

<dl>
<dd>

**precision:** `Option<i64>` — The decimal precision of the result.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.stocks.<a href="/src/api/resources/stocks/client.rs">get_symbols</a>(size: Option&lt;Option&lt;i64&gt;&gt;, mode: Option&lt;Option&lt;String&gt;&gt;, type: Option&lt;Option&lt;String&gt;&gt;, country: Option&lt;Option&lt;String&gt;&gt;, cursor: Option&lt;Option&lt;String&gt;&gt;) -> Result&lt;CursorPageTCustomizedSymbolsOutFullStocks, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get list of available symbols
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .stocks
        .get_symbols(
            &StocksGetSymbolsQueryRequest {
                size: None,
                mode: None,
                r#type: None,
                country: None,
                cursor: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**size:** `Option<i64>` — The number of items per page.
    
</dd>
</dl>

<dl>
<dd>

**mode:** `Option<String>` — The mode of the response.
    
</dd>
</dl>

<dl>
<dd>

**type:** `Option<String>` — Type of the instrument.
    
</dd>
</dl>

<dl>
<dd>

**country:** `Option<String>` — Country of the instrument.
    
</dd>
</dl>

<dl>
<dd>

**cursor:** `Option<String>` — Cursor for the next page
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.stocks.<a href="/src/api/resources/stocks/client.rs">get_insights</a>(cursor: Option&lt;Option&lt;String&gt;&gt;, size: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;CursorPageTCustomizedNewsOut, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get recent stocks insights.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .stocks
        .get_insights(
            &StocksGetInsightsQueryRequest {
                cursor: None,
                size: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**cursor:** `Option<String>` — Cursor for the next page
    
</dd>
</dl>

<dl>
<dd>

**size:** `Option<i64>` — The number of items per page.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.stocks.<a href="/src/api/resources/stocks/client.rs">stock_get_countries</a>() -> Result&lt;CountriesList, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get list of available countries
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client.stocks.stock_get_countries(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.stocks.<a href="/src/api/resources/stocks/client.rs">get_markets</a>(mic: Option&lt;Option&lt;String&gt;&gt;) -> Result&lt;Vec&lt;MarketResponse&gt;, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get details about the markets available in this API.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .stocks
        .get_markets(
            &GetMarketsQueryRequest {
                mic: Some("XNYS".to_string()),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**mic:** `Option<String>` — Optional list of comma separated MIC codes for which market to show data for. All market will be included if MIC code is not specified.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.stocks.<a href="/src/api/resources/stocks/client.rs">get_market_status</a>(mic: Option&lt;Option&lt;String&gt;&gt;) -> Result&lt;Vec&lt;MarketStatusResponse&gt;, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get the current status (open or closed) of a market. It takes holidays and half-days into account but does not factor in circuit breakers or halts.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .stocks
        .get_market_status(
            &GetMarketStatusQueryRequest {
                mic: Some("XNYS".to_string()),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**mic:** `Option<String>` — Optional list of comma separated MIC codes for which market to show data for. All market will be included if MIC code is not specified.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.stocks.<a href="/src/api/resources/stocks/client.rs">get_trading_hours</a>(mic: Option&lt;Option&lt;String&gt;&gt;, start: Option&lt;String&gt;, end: Option&lt;String&gt;) -> Result&lt;Vec&lt;TradingHoursResponse&gt;, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get trading hours. It takes half-days into account.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .stocks
        .get_trading_hours(
            &GetTradingHoursQueryRequest {
                mic: Some("XNAS".to_string()),
                start: NaiveDate::parse_from_str("2025-01-01", "%Y-%m-%d").unwrap(),
                end: NaiveDate::parse_from_str("2025-01-31", "%Y-%m-%d").unwrap(),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**mic:** `Option<String>` — Optional list of comma separated MIC codes for which market to show data for. All market will be included if MIC code is not specified.
    
</dd>
</dl>

<dl>
<dd>

**start:** `String` — Show holidays starting at this date.
    
</dd>
</dl>

<dl>
<dd>

**end:** `String` — Show holidays until this date.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.stocks.<a href="/src/api/resources/stocks/client.rs">get_market_holidays</a>(mic: Option&lt;Option&lt;String&gt;&gt;, start: Option&lt;String&gt;, end: Option&lt;String&gt;) -> Result&lt;Vec&lt;MarketHolidayResponse&gt;, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get market holidays. It takes half-days into account.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .stocks
        .get_market_holidays(
            &GetMarketHolidaysQueryRequest {
                mic: Some("XNYS".to_string()),
                start: NaiveDate::parse_from_str("2026-02-20", "%Y-%m-%d").unwrap(),
                end: NaiveDate::parse_from_str("2026-02-27", "%Y-%m-%d").unwrap(),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**mic:** `Option<String>` — Specify comma separated list of MIC codes for which market to show data for.
    
</dd>
</dl>

<dl>
<dd>

**start:** `String` — Show holidays starting at this date.
    
</dd>
</dl>

<dl>
<dd>

**end:** `String` — Show holidays until this date.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.stocks.<a href="/src/api/resources/stocks/client.rs">get_stock_data</a>(symbol: String) -> Result&lt;StockDataFlatResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .stocks
        .get_stock_data(&"AAPL".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbol:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.stocks.<a href="/src/api/resources/stocks/client.rs">get_historical_ohlc</a>(symbol: String, resolution: Option&lt;HistoricalDataResolution&gt;, start: Option&lt;i64&gt;, end: Option&lt;i64&gt;) -> Result&lt;HistoricalOhlcResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get historical OHLC candles for a symbol in a selected resolution and time range.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .stocks
        .get_historical_ohlc(
            &"AAPL".to_string(),
            &StocksGetHistoricalOhlcQueryRequest {
                resolution: HistoricalDataResolution::Value86400,
                start: 1797206400,
                end: 1797552000,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbol:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**resolution:** `HistoricalDataResolution` — Resolution in seconds.
    
</dd>
</dl>

<dl>
<dd>

**start:** `i64` — Unix timestamp (inclusive).
    
</dd>
</dl>

<dl>
<dd>

**end:** `i64` — Unix timestamp (exclusive).
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.stocks.<a href="/src/api/resources/stocks/client.rs">get_historical_ticks</a>(symbol: String, start: Option&lt;i64&gt;, end: Option&lt;i64&gt;, cursor: Option&lt;Option&lt;String&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;CursorPageTCustomizedHistoricalRawTick, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get raw historical ticks for a symbol in a selected time range using cursor pagination.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .stocks
        .get_historical_ticks(
            &"AAPL".to_string(),
            &StocksGetHistoricalTicksQueryRequest {
                start: 1797345000,
                end: 1797345060,
                cursor: None,
                limit: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbol:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**start:** `i64` — Unix timestamp (inclusive).
    
</dd>
</dl>

<dl>
<dd>

**end:** `i64` — Unix timestamp (exclusive).
    
</dd>
</dl>

<dl>
<dd>

**cursor:** `Option<String>` — Cursor for the next page
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` — The number of ticks per page.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## commodities
<details><summary><code>client.commodities.<a href="/src/api/resources/commodities/client.rs">get_quotes</a>(symbols: Option&lt;String&gt;, precision: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;LastQuotes, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get the last quote tick for the provided symbols.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .commodities
        .get_quotes(
            &CommoditiesGetQuotesQueryRequest {
                symbols: "GOLD,BRENT".to_string(),
                precision: Some(2),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbols:** `String` — Comma separated list of symbols.
    
</dd>
</dl>

<dl>
<dd>

**precision:** `Option<i64>` — The decimal precision of the result.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.commodities.<a href="/src/api/resources/commodities/client.rs">get_quote</a>(symbol: Option&lt;String&gt;, precision: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;LastQuote, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get the last quote tick for the provided symbol.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .commodities
        .get_quote(
            &CommoditiesGetQuoteQueryRequest {
                symbol: "GOLD".to_string(),
                precision: Some(2),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbol:** `String` — The symbol to get the quote for.
    
</dd>
</dl>

<dl>
<dd>

**precision:** `Option<i64>` — The decimal precision of the result.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.commodities.<a href="/src/api/resources/commodities/client.rs">get_symbols</a>(size: Option&lt;Option&lt;i64&gt;&gt;, mode: Option&lt;Option&lt;String&gt;&gt;, type: Option&lt;Option&lt;String&gt;&gt;, country: Option&lt;Option&lt;String&gt;&gt;, cursor: Option&lt;Option&lt;String&gt;&gt;) -> Result&lt;CursorPageTCustomizedSymbolsOutFull, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get list of available symbols
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .commodities
        .get_symbols(
            &CommoditiesGetSymbolsQueryRequest {
                size: None,
                mode: None,
                r#type: None,
                country: None,
                cursor: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**size:** `Option<i64>` — The number of items per page.
    
</dd>
</dl>

<dl>
<dd>

**mode:** `Option<String>` — The mode of the response.
    
</dd>
</dl>

<dl>
<dd>

**type:** `Option<String>` — Type of the instrument.
    
</dd>
</dl>

<dl>
<dd>

**country:** `Option<String>` — Country of the instrument.
    
</dd>
</dl>

<dl>
<dd>

**cursor:** `Option<String>` — Cursor for the next page
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.commodities.<a href="/src/api/resources/commodities/client.rs">get_insights</a>(cursor: Option&lt;Option&lt;String&gt;&gt;, size: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;CursorPageTCustomizedNewsOut, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get recent commodities insights.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .commodities
        .get_insights(
            &CommoditiesGetInsightsQueryRequest {
                cursor: None,
                size: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**cursor:** `Option<String>` — Cursor for the next page
    
</dd>
</dl>

<dl>
<dd>

**size:** `Option<i64>` — The number of items per page.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.commodities.<a href="/src/api/resources/commodities/client.rs">get_types</a>() -> Result&lt;CommodityTypesList, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get list of available commodity types
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client.commodities.get_types(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.commodities.<a href="/src/api/resources/commodities/client.rs">get_historical_ohlc</a>(symbol: String, resolution: Option&lt;HistoricalDataResolution&gt;, start: Option&lt;i64&gt;, end: Option&lt;i64&gt;) -> Result&lt;HistoricalOhlcResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get historical OHLC candles for a symbol in a selected resolution and time range.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .commodities
        .get_historical_ohlc(
            &"GOLD".to_string(),
            &CommoditiesGetHistoricalOhlcQueryRequest {
                resolution: HistoricalDataResolution::Value86400,
                start: 1797206400,
                end: 1797552000,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbol:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**resolution:** `HistoricalDataResolution` — Resolution in seconds.
    
</dd>
</dl>

<dl>
<dd>

**start:** `i64` — Unix timestamp (inclusive).
    
</dd>
</dl>

<dl>
<dd>

**end:** `i64` — Unix timestamp (exclusive).
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.commodities.<a href="/src/api/resources/commodities/client.rs">get_historical_ticks</a>(symbol: String, start: Option&lt;i64&gt;, end: Option&lt;i64&gt;, cursor: Option&lt;Option&lt;String&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;CursorPageTCustomizedHistoricalRawTick, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Get raw historical ticks for a symbol in a selected time range using cursor pagination.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use tradewatch_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        api_key: Some("<value>".to_string()),
        ..Default::default()
    };
    let client = APIClient::new(config).expect("Failed to build client");
    client
        .commodities
        .get_historical_ticks(
            &"GOLD".to_string(),
            &CommoditiesGetHistoricalTicksQueryRequest {
                start: 1797345000,
                end: 1797345060,
                cursor: None,
                limit: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**symbol:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**start:** `i64` — Unix timestamp (inclusive).
    
</dd>
</dl>

<dl>
<dd>

**end:** `i64` — Unix timestamp (exclusive).
    
</dd>
</dl>

<dl>
<dd>

**cursor:** `Option<String>` — Cursor for the next page
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` — The number of ticks per page.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>
