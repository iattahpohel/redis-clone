//! Binary entry point for Redis Clone server

use anyhow::Result;
use redis_clone::{Config, Server};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<()> {
    let config = Config::new();
    let addr = config.bind_addr();
    let listener = TcpListener::bind(&addr).await?;
    
    println!("Redis clone server listening on {}", addr);
    
    let server = Server::new();

    loop {
        match listener.accept().await {
            Ok((stream, addr)) => {
                println!("New client connected: {}", addr);
                let server = server.clone();
                
                tokio::spawn(async move {
                    if let Err(e) = server.handle_client(stream).await {
                        eprintln!("Error handling client {}: {}", addr, e);
                    }
                });
            }
            Err(e) => {
                eprintln!("Error accepting connection: {}", e);
            }
        }
    }
}

