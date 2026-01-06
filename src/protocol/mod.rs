//! Protocol module for handling Redis communication protocols
//!
//! Currently supports RESP (Redis Serialization Protocol)

pub mod resp;

pub use resp::{RespParser, Value};

