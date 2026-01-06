//! Example: Basic usage of Redis Clone library
//!
//! This example demonstrates how to use the Redis Clone library
//! programmatically without starting a server.

use redis_clone::{Server, Storage};
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Create a storage instance
    let storage = Storage::new();

    // Set some values
    storage.set("key1".to_string(), "value1".to_string(), None);
    storage.set("key2".to_string(), "value2".to_string(), Some(1000)); // 1 second TTL

    // Get values
    println!("key1: {:?}", storage.get("key1"));
    println!("key2: {:?}", storage.get("key2"));

    // Wait for TTL to expire
    sleep(Duration::from_millis(1100)).await;

    // Check if key2 expired
    println!("key2 after TTL: {:?}", storage.get("key2"));

    // Check existence
    println!(
        "Exists count: {}",
        storage.exists(&["key1".to_string(), "key2".to_string()])
    );

    // List keys
    println!("All keys: {:?}", storage.keys("*"));

    Ok(())
}
