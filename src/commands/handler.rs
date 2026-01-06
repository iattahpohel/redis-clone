use crate::protocol::Value;
use crate::storage::Storage;
use anyhow::Result;

pub struct CommandHandler {
    storage: Storage,
}

impl CommandHandler {
    pub fn new(storage: Storage) -> Self {
        Self { storage }
    }

    pub fn handle(&self, command: Vec<String>) -> Result<Value> {
        if command.is_empty() {
            return Ok(Value::Error("ERR empty command".to_string()));
        }

        let cmd = command[0].to_uppercase();
        match cmd.as_str() {
            "PING" => self.handle_ping(&command[1..]),
            "SET" => self.handle_set(&command[1..]),
            "GET" => self.handle_get(&command[1..]),
            "DEL" => self.handle_del(&command[1..]),
            "EXISTS" => self.handle_exists(&command[1..]),
            "KEYS" => self.handle_keys(&command[1..]),
            _ => Ok(Value::Error(format!("ERR unknown command '{}'", cmd))),
        }
    }

    fn handle_ping(&self, args: &[String]) -> Result<Value> {
        if args.is_empty() {
            Ok(Value::SimpleString("PONG".to_string()))
        } else {
            Ok(Value::BulkString(Some(args[0].clone())))
        }
    }

    fn handle_set(&self, args: &[String]) -> Result<Value> {
        if args.len() < 2 {
            return Ok(Value::Error("ERR wrong number of arguments for 'set' command".to_string()));
        }

        let key = args[0].clone();
        let value = args[1].clone();
        let mut expiry_ms: Option<u64> = None;

        // Handle PX (milliseconds) or EX (seconds) options
        if args.len() >= 4 {
            let option = args[2].to_uppercase();
            if option == "PX" {
                expiry_ms = args[3].parse().ok();
            } else if option == "EX" {
                if let Ok(seconds) = args[3].parse::<u64>() {
                    expiry_ms = Some(seconds * 1000);
                }
            }
        }

        self.storage.set(key, value, expiry_ms);
        Ok(Value::SimpleString("OK".to_string()))
    }

    fn handle_get(&self, args: &[String]) -> Result<Value> {
        if args.is_empty() {
            return Ok(Value::Error("ERR wrong number of arguments for 'get' command".to_string()));
        }

        match self.storage.get(&args[0]) {
            Some(value) => Ok(Value::BulkString(Some(value))),
            None => Ok(Value::BulkString(None)),
        }
    }

    fn handle_del(&self, args: &[String]) -> Result<Value> {
        if args.is_empty() {
            return Ok(Value::Error("ERR wrong number of arguments for 'del' command".to_string()));
        }

        let count = self.storage.del(args);
        Ok(Value::Integer(count as i64))
    }

    fn handle_exists(&self, args: &[String]) -> Result<Value> {
        if args.is_empty() {
            return Ok(Value::Error("ERR wrong number of arguments for 'exists' command".to_string()));
        }

        let count = self.storage.exists(args);
        Ok(Value::Integer(count as i64))
    }

    fn handle_keys(&self, args: &[String]) -> Result<Value> {
        let pattern = if args.is_empty() { "*" } else { &args[0] };
        let keys = self.storage.keys(pattern);
        
        let values: Vec<Value> = keys
            .into_iter()
            .map(|k| Value::BulkString(Some(k)))
            .collect();
        
        Ok(Value::Array(Some(values)))
    }
}

