use anyhow::{anyhow, Result};
use bytes::{Buf, BytesMut};

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    SimpleString(String),
    Error(String),
    Integer(i64),
    BulkString(Option<String>),
    Array(Option<Vec<Value>>),
}

pub struct RespParser;

impl RespParser {
    pub fn parse(data: &mut BytesMut) -> Result<Option<Value>> {
        if data.is_empty() {
            return Ok(None);
        }

        let value = Self::parse_value(data)?;
        Ok(Some(value))
    }

    fn parse_value(data: &mut BytesMut) -> Result<Value> {
        if data.is_empty() {
            return Err(anyhow!("Unexpected end of input"));
        }

        let byte = data[0];
        match byte {
            b'+' => Self::parse_simple_string(data),
            b'-' => Self::parse_error(data),
            b':' => Self::parse_integer(data),
            b'$' => Self::parse_bulk_string(data),
            b'*' => Self::parse_array(data),
            _ => Err(anyhow!("Unknown RESP type: {}", byte as char)),
        }
    }

    fn parse_simple_string(data: &mut BytesMut) -> Result<Value> {
        data.advance(1); // Skip '+'
        let line = Self::read_line(data)?;
        Ok(Value::SimpleString(line))
    }

    fn parse_error(data: &mut BytesMut) -> Result<Value> {
        data.advance(1); // Skip '-'
        let line = Self::read_line(data)?;
        Ok(Value::Error(line))
    }

    fn parse_integer(data: &mut BytesMut) -> Result<Value> {
        data.advance(1); // Skip ':'
        let line = Self::read_line(data)?;
        let num: i64 = line.parse()?;
        Ok(Value::Integer(num))
    }

    fn parse_bulk_string(data: &mut BytesMut) -> Result<Value> {
        data.advance(1); // Skip '$'
        let len_line = Self::read_line(data)?;
        let len: i64 = len_line.parse()?;

        if len == -1 {
            return Ok(Value::BulkString(None));
        }

        if len < 0 {
            return Err(anyhow!("Invalid bulk string length: {}", len));
        }

        let len = len as usize;
        if data.len() < len + 2 {
            return Err(anyhow!("Incomplete bulk string"));
        }

        let string = String::from_utf8(data[..len].to_vec())?;
        data.advance(len + 2); // Skip string + \r\n

        Ok(Value::BulkString(Some(string)))
    }

    fn parse_array(data: &mut BytesMut) -> Result<Value> {
        data.advance(1); // Skip '*'
        let len_line = Self::read_line(data)?;
        let len: i64 = len_line.parse()?;

        if len == -1 {
            return Ok(Value::Array(None));
        }

        if len < 0 {
            return Err(anyhow!("Invalid array length: {}", len));
        }

        let mut elements = Vec::new();
        for _ in 0..len {
            let value = Self::parse_value(data)?;
            elements.push(value);
        }

        Ok(Value::Array(Some(elements)))
    }

    fn read_line(data: &mut BytesMut) -> Result<String> {
        let end = data
            .windows(2)
            .position(|w| w == b"\r\n")
            .ok_or_else(|| anyhow!("Expected \\r\\n"))?;

        let line = String::from_utf8(data[..end].to_vec())?;
        data.advance(end + 2); // Skip line + \r\n

        Ok(line)
    }
}

impl Value {
    pub fn serialize(&self) -> String {
        match self {
            Value::SimpleString(s) => format!("+{}\r\n", s),
            Value::Error(e) => format!("-{}\r\n", e),
            Value::Integer(i) => format!(":{}\r\n", i),
            Value::BulkString(None) => "$-1\r\n".to_string(),
            Value::BulkString(Some(s)) => format!("${}\r\n{}\r\n", s.len(), s),
            Value::Array(None) => "*-1\r\n".to_string(),
            Value::Array(Some(arr)) => {
                let mut result = format!("*{}\r\n", arr.len());
                for val in arr {
                    result.push_str(&val.serialize());
                }
                result
            }
        }
    }

    pub fn to_command(&self) -> Result<Vec<String>> {
        match self {
            Value::Array(Some(arr)) => {
                let mut cmd = Vec::new();
                for val in arr {
                    if let Value::BulkString(Some(s)) = val {
                        cmd.push(s.clone());
                    } else {
                        return Err(anyhow!("Command must be array of bulk strings"));
                    }
                }
                Ok(cmd)
            }
            _ => Err(anyhow!("Command must be an array")),
        }
    }
}
