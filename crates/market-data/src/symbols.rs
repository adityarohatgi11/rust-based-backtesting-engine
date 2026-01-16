//! Stock and ETF Symbol Lists
//!
//! Comprehensive lists of tradeable symbols for market data ingestion.

/// S&P 500 stocks (top ~100 by market cap for performance)
pub const SP500_TOP_100: &[&str] = &[
    // Tech
    "AAPL", "MSFT", "GOOGL", "GOOG", "AMZN", "NVDA", "META", "TSLA", "AVGO", "ORCL", "ADBE", "CRM",
    "CSCO", "ACN", "AMD", "INTC", "IBM", "TXN", "QCOM", "NOW", "INTU", "AMAT", "MU", "LRCX", "ADI",
    "SNPS", "KLAC", "CDNS", "MCHP", "FTNT", // Finance
    "BRK-B", "JPM", "V", "MA", "BAC", "WFC", "GS", "MS", "BLK", "SCHW", "AXP", "C", "SPGI", "MMC",
    "PGR", "CB", "AON", "CME", "ICE", "MCO", // Healthcare
    "UNH", "JNJ", "LLY", "PFE", "ABBV", "MRK", "TMO", "ABT", "DHR", "BMY", "AMGN", "MDT", "ISRG",
    "GILD", "VRTX", "REGN", "SYK", "BSX", "ZTS", "CVS", // Consumer
    "WMT", "PG", "KO", "PEP", "COST", "MCD", "NKE", "SBUX", "TGT", "LOW", "HD", "TJX", "EL", "CL",
    "MDLZ", "GIS", "K", "KHC", "HSY", "MKC", // Industrial
    "CAT", "HON", "UNP", "RTX", "BA", "DE", "GE", "LMT", "MMM", "UPS",
];

/// Major ETFs
pub const MAJOR_ETFS: &[&str] = &[
    // Broad Market
    "SPY", "QQQ", "IWM", "DIA", "VTI", "VOO", "IVV", "VTV", "VUG", "VIG", // Sector
    "XLF", "XLK", "XLE", "XLV", "XLI", "XLP", "XLY", "XLB", "XLU", "XLRE",
    // International
    "EFA", "EEM", "VEA", "VWO", "IEFA", "IEMG", // Bonds
    "TLT", "BND", "AGG", "LQD", "HYG", "TIP", // Commodities
    "GLD", "SLV", "USO", "GDX", // Thematic
    "ARKK", "ARKG", "ARKF", "ARKW", "ARKQ", "SMH", "SOXX", "XBI", "IBB", "KWEB",
];

/// All symbols combined
pub fn all_symbols() -> Vec<&'static str> {
    let mut symbols = Vec::new();
    symbols.extend_from_slice(SP500_TOP_100);
    symbols.extend_from_slice(MAJOR_ETFS);
    symbols
}

/// Get symbol count
pub fn symbol_count() -> usize {
    SP500_TOP_100.len() + MAJOR_ETFS.len()
}
