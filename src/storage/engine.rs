use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct Storage {
    data: Arc<RwLock<HashMap<String, Entry>>>,
}

#[derive(Clone)]
struct Entry {
    value: String,
    expires_at: Option<Instant>,
}

impl Storage {
    pub fn new() -> Self {
        Self {
            data: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn set(&self, key: String, value: String, expiry_ms: Option<u64>) {
        let mut data = self.data.write().unwrap();
        let expires_at = expiry_ms.map(|ms| Instant::now() + Duration::from_millis(ms));
        data.insert(key, Entry { value, expires_at });
    }

    pub fn get(&self, key: &str) -> Option<String> {
        let mut data = self.data.write().unwrap();
        
        if let Some(entry) = data.get(key) {
            // Check if expired
            if let Some(expires_at) = entry.expires_at {
                if Instant::now() > expires_at {
                    data.remove(key);
                    return None;
                }
            }
            Some(entry.value.clone())
        } else {
            None
        }
    }

    pub fn del(&self, keys: &[String]) -> usize {
        let mut data = self.data.write().unwrap();
        let mut count = 0;
        
        for key in keys {
            if data.remove(key).is_some() {
                count += 1;
            }
        }
        
        count
    }

    pub fn exists(&self, keys: &[String]) -> usize {
        let data = self.data.read().unwrap();
        let mut count = 0;
        
        for key in keys {
            if let Some(entry) = data.get(key) {
                // Check if expired
                if let Some(expires_at) = entry.expires_at {
                    if Instant::now() > expires_at {
                        continue;
                    }
                }
                count += 1;
            }
        }
        
        count
    }

    pub fn keys(&self, pattern: &str) -> Vec<String> {
        let data = self.data.read().unwrap();
        let mut result = Vec::new();
        let now = Instant::now();
        
        for (key, entry) in data.iter() {
            // Check if expired
            if let Some(expires_at) = entry.expires_at {
                if now > expires_at {
                    continue;
                }
            }
            
            // Simple pattern matching (supports * wildcard)
            if Self::match_pattern(key, pattern) {
                result.push(key.clone());
            }
        }
        
        result
    }

    fn match_pattern(key: &str, pattern: &str) -> bool {
        if pattern == "*" {
            return true;
        }
        
        // Simple wildcard matching
        let pattern_parts: Vec<&str> = pattern.split('*').collect();
        if pattern_parts.len() == 1 {
            return key == pattern;
        }
        
        let mut key_pos = 0;
        for (i, part) in pattern_parts.iter().enumerate() {
            if part.is_empty() {
                continue;
            }
            
            if i == 0 {
                // Must start with first part
                if !key.starts_with(part) {
                    return false;
                }
                key_pos = part.len();
            } else if i == pattern_parts.len() - 1 {
                // Must end with last part
                if !key[key_pos..].ends_with(part) {
                    return false;
                }
            } else {
                // Must contain middle parts
                if let Some(pos) = key[key_pos..].find(part) {
                    key_pos += pos + part.len();
                } else {
                    return false;
                }
            }
        }
        
        true
    }
}

