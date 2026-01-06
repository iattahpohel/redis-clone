use crate::commands::CommandHandler;
use crate::protocol::RespParser;
use crate::storage::Storage;
use anyhow::Result;
use bytes::BytesMut;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

#[derive(Clone)]
pub struct Server {
    handler: Arc<CommandHandler>,
}

impl Server {
    pub fn new() -> Self {
        let storage = Storage::new();
        let handler = CommandHandler::new(storage);
        Self {
            handler: Arc::new(handler),
        }
    }

    pub async fn handle_client(&self, mut stream: TcpStream) -> Result<()> {
        let mut buffer = BytesMut::with_capacity(1024);

        loop {
            // Read data from client
            let n = stream.read_buf(&mut buffer).await?;
            if n == 0 {
                break; // Connection closed
            }

            // Parse RESP command
            if let Some(value) = RespParser::parse(&mut buffer)? {
                let command = value.to_command()?;
                
                // Handle command
                let response = self.handler.handle(command)?;
                
                // Send response
                let response_bytes = response.serialize();
                stream.write_all(response_bytes.as_bytes()).await?;
            }
        }

        Ok(())
    }
}

