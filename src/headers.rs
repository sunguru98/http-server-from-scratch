use std::collections::HashMap;

use anyhow::{Result, bail};

use crate::SEPERATOR;

pub fn is_valid_token(token: &str) -> bool {
    token.chars().all(|c| match c {
        'A'..='Z'
        | 'a'..='z'
        | '0'..='9'
        | '!'
        | '#'
        | '$'
        | '%'
        | '&'
        | '\''
        | '*'
        | '+'
        | '-'
        | '.'
        | '^'
        | '_'
        | '`'
        | '|'
        | '~' => true,
        _ => false,
    })
}

#[derive(Debug, Default)]
pub struct Headers(pub HashMap<String, String>);

impl Headers {
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    pub fn get(&self, name: &str) -> String {
        self.0
            .get(&name.to_ascii_lowercase())
            .unwrap_or(&String::new())
            .to_string()
    }

    pub fn set(&mut self, name: &str, value: &str) {
        let name = name.to_ascii_lowercase();
        if let Some(prev_value) = self.0.get_mut(&name) {
            *prev_value += &format!(", {}", value.to_string());
        } else {
            self.0.insert(name, value.to_string());
        }
    }

    pub fn delete(&mut self, name: &str) -> Option<String> {
        self.0.remove(&name.to_ascii_lowercase())
    }

    pub fn replace(&mut self, name: &str, new_value: &str) {
        self.delete(name);
        self.0
            .insert(name.to_ascii_lowercase(), new_value.to_string());
    }

    pub fn parse(&mut self, data: &str) -> Result<(usize, bool)> {
        let mut bytes_parsed = 0;
        loop {
            let data_to_check = &data[bytes_parsed..];

            if let Some(index) = data_to_check.find(SEPERATOR) {
                // Empty header check
                if index == 0 {
                    bytes_parsed += SEPERATOR.len();
                    return Ok((bytes_parsed, true));
                }

                let (first, _) = &data_to_check.split_at(index);
                let (name, value) = first.split_once(":").unwrap_or_default();

                if name.is_empty() || value.is_empty() {
                    bail!("Malformed Header line")
                }

                let value = value.trim();
                if name.ends_with(" ") {
                    bail!("Malformed Header name");
                }

                if !is_valid_token(name) {
                    bail!("Invalid Header name")
                }

                self.set(name, value);
                bytes_parsed += index + SEPERATOR.len();
            } else {
                return Ok((bytes_parsed, false));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use anyhow::Result;

    use crate::Headers;

    #[test]
    pub fn test_valid_single_header() -> Result<()> {
        let mut headers = Headers::new();
        let data = "Host: localhost:42069\r\nFooFoo:    barbar\r\nFooFoo: carcar\r\n\r\n";

        let mut index = 0;
        loop {
            let result = headers.parse(&data[index..]);
            assert!(!result.is_err());
            let (bytes_parsed, is_done) = result?;
            if is_done {
                assert_eq!(bytes_parsed, data.len());
                assert!(is_done);
                assert_eq!(headers.get("Host"), "localhost:42069");
                assert_eq!(headers.get("FooFoo"), "barbar,carcar");
                break;
            }

            index += bytes_parsed;
        }

        Ok(())
    }

    #[test]
    pub fn test_invalid_spacing_header() -> Result<()> {
        let mut headers = Headers::new();
        let data = "  Host : localhost:42069   \r\n\r\n";
        let result = headers.parse(data);
        assert!(result.is_err());

        Ok(())
    }

    #[test]
    pub fn test_invalid_character_header() -> Result<()> {
        let mut headers = Headers::new();
        let data = "H©st: localhost:42069\r\n\r\n";
        let result = headers.parse(data);
        assert!(result.is_err());

        Ok(())
    }
}
