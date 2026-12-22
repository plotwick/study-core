//! Market data that is not a bar: quotes, trades, and order books.

/// The last trade and the best prices of a symbol. A price that a provider did not send is `None`.
/// Never use 0 for it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Quote {
    /// UTC epoch milliseconds.
    pub time_ms: i64,
    pub last: Option<f64>,
    pub bid: Option<f64>,
    pub bid_size: Option<f64>,
    pub ask: Option<f64>,
    pub ask_size: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Trade {
    /// UTC epoch milliseconds.
    pub time_ms: i64,
    pub price: f64,
    pub size: f64,
    /// The name that the provider uses for the exchange.
    pub exchange: String,
}

/// The open orders of a symbol. The best price comes first on each side.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OrderBook {
    /// UTC epoch milliseconds.
    pub time_ms: i64,
    /// The origin of the book, for example "NASDAQ_BOOK" or "SMART".
    pub source: String,
    pub bids: Vec<BookLevel>,
    pub asks: Vec<BookLevel>,
}

/// All orders at one price.
#[derive(Clone, Debug, PartialEq)]
pub struct BookLevel {
    pub price: f64,
    /// The sum of all orders at this price.
    pub size: f64,
    /// Empty when the provider does not give the makers.
    pub makers: Vec<BookMaker>,
}

/// A market maker or an exchange with orders at one price.
#[derive(Clone, Debug, PartialEq)]
pub struct BookMaker {
    pub id: String,
    pub size: f64,
}
