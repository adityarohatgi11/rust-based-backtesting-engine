//! Core matching engine for order execution
//!
//! This crate provides:
//! - Order book management
//! - Price-time priority matching
//! - Trade execution

pub mod execution;
pub mod matching;
pub mod risk;

pub use matching::engine::MatchingEngine;
pub use matching::orderbook::OrderBook;
