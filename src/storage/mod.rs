//! Storage module for managing key-value data
//!
//! Provides in-memory storage with TTL (Time To Live) support

mod engine;

pub use engine::Storage;

