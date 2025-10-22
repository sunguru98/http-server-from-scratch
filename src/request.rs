use std::io::Read;

use anyhow::{Result, bail};

use crate::{Headers, SEPERATOR};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RequestStatus {
    Initialized,
    Headers,
    Body,
    Done,
}

impl Default for RequestStatus {
    fn default() -> Self {
        Self::Initialized
    }
}

#[derive(Debug, Default)]
pub struct RequestLine {
    pub version: String,
    pub request_target: String,
    pub method: String,
}

impl RequestLine {
    pub fn validate(&self) -> Result<()> {
        if self.version != "HTTP/1.1" {
            bail!("Unsupported HTTP Version")
        }

        Ok(())
    }

    pub fn parse(raw_request: &str) -> Result<(Option<Self>, usize)> {
        let first_part = raw_request.find(SEPERATOR);
        if first_part.is_none() {
            return Ok((None, 0));
        }

        let bytes_parsed = first_part.unwrap() + SEPERATOR.len();

        let (first_part, _) = raw_request.split_at(first_part.unwrap());
        let parts = first_part.split(" ").collect::<Vec<&str>>();

        if parts.len() != 3 {
            return Ok((None, 0));
        }

        let request_line = Self {
            method: parts[0].to_owned(),
            request_target: parts[1].to_owned(),
            version: parts[2].to_owned(),
        };

        request_line.validate()?;

        Ok((Some(request_line), bytes_parsed))
    }
}

#[derive(Debug, Default)]
pub struct Request {
    pub status: RequestStatus,
    pub request_line: RequestLine,
    pub headers: Headers,
    pub body: Vec<u8>,
}

impl Request {
    pub fn request_from_reader<R: Read>(mut reader: R) -> Result<Self> {
        let mut request = Request::default();
        let mut buffer = [0u8; 2048];
        let mut byte_index = 0;
        let mut offset = 0;

        let bytes_read = reader.read(&mut buffer)?;
        while request.status != RequestStatus::Done {
            byte_index += bytes_read;
            let bytes_parsed = request.parse(&buffer[offset..byte_index])?;
            offset += bytes_parsed;
        }

        Ok(request)
    }

    pub fn parse(&mut self, bytes: &[u8]) -> Result<usize> {
        let raw_request = std::str::from_utf8(&bytes).unwrap();
        let mut total_parsed = 0;
        match self.status {
            RequestStatus::Initialized => {
                let (request_line, bytes_parsed) = RequestLine::parse(raw_request)?;
                if request_line.is_none() {
                    return Ok(0);
                }

                if bytes_parsed == 0 {
                    return Ok(0);
                }

                self.request_line = request_line.unwrap();
                total_parsed += bytes_parsed;
                self.status = RequestStatus::Headers;

                return Ok(total_parsed);
            }
            RequestStatus::Headers => {
                let (headers_parsed, is_done) = self.headers.parse(raw_request)?;
                total_parsed += headers_parsed;

                if is_done {
                    self.status = RequestStatus::Body;
                }

                return Ok(total_parsed);
            }
            RequestStatus::Body => {
                let content_length = self.headers.get("Content-Length");
                if content_length.is_empty() {
                    self.status = RequestStatus::Done;
                    return Ok(0);
                }

                let content_length = content_length.parse::<usize>()?;
                self.body = [&self.body, raw_request.as_bytes()].concat();

                if content_length == self.body.len() {
                    self.status = RequestStatus::Done;
                }

                if raw_request.is_empty() && content_length != self.body.len() {
                    bail!("Received body shorter than said content length")
                }

                Ok(raw_request.len())
            }
            RequestStatus::Done => {
                return Ok(0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use anyhow::Result;

    use crate::{ChunkReader, Request};

    #[test]
    pub fn test_request_line_chunk_3() -> Result<()> {
        let chunk_reader = ChunkReader::new("GET / HTTP/1.1\r\nHost: localhost:42069\r\nUser-Agent: curl/7.81.0\r\nAccept: */*\r\n\r\n".to_string(), 3);
        let request = Request::request_from_reader(chunk_reader);
        assert!(request.is_ok());
        let request = request?;
        assert_eq!(request.request_line.method, "GET");
        assert_eq!(request.request_line.request_target, "/");
        assert_eq!(request.request_line.version, "HTTP/1.1");

        Ok(())
    }

    #[test]
    pub fn test_request_line_chunk_1() -> Result<()> {
        let chunk_reader = ChunkReader::new("GET /coffee HTTP/1.1\r\nHost: localhost:42069\r\nUser-Agent: curl/7.81.0\r\nAccept: */*\r\n\r\n".to_string(), 1);
        let request = Request::request_from_reader(chunk_reader);

        assert!(request.is_ok());
        let request = request?;
        assert_eq!(request.request_line.method, "GET");
        assert_eq!(request.request_line.request_target, "/coffee");
        assert_eq!(request.request_line.version, "HTTP/1.1");

        Ok(())
    }

    #[test]
    pub fn test_standard_headers_chunk_3() -> Result<()> {
        let chunk_reader = ChunkReader::new(
            "GET / HTTP/1.1\r\nHost: localhost:42069\r\nUser-Agent: curl/7.81.0\r\nAccept: */*\r\n\r\n".to_string(),
            3,
        );

        let request = Request::request_from_reader(chunk_reader);
        assert!(request.is_ok());
        let request = request?;

        assert_eq!(request.headers.get("Host"), "localhost:42069".to_string());
        assert_eq!(request.headers.get("User-Agent"), "curl/7.81.0".to_string());
        assert_eq!(request.headers.get("Accept"), "*/*".to_string());

        Ok(())
    }

    #[test]
    pub fn test_malformed_headers_chunk_3() -> Result<()> {
        let chunk_reader = ChunkReader::new(
            "GET / HTTP/1.1\r\nHost localhost:42069\r\n\r\n".to_string(),
            3,
        );
        let request = Request::request_from_reader(chunk_reader);
        assert!(request.is_err());

        Ok(())
    }

    #[test]
    pub fn test_body_shorter_than_content_length() -> Result<()> {
        let chunk_reader = ChunkReader::new(
            [
                "POST /submit HTTP/1.1\r\n",
                "Host: localhost:42069\r\n",
                "Content-Length: 20\r\n",
                "\r\n",
                "partial content",
            ]
            .concat(),
            3,
        );
        let request = Request::request_from_reader(chunk_reader);
        assert!(request.is_err());

        Ok(())
    }

    #[test]
    pub fn test_standard_body() -> Result<()> {
        let chunk_reader = ChunkReader::new(
            [
                "POST /submit HTTP/1.1\r\n",
                "Host: localhost:42069\r\n",
                "Content-Length: 13\r\n",
                "\r\n",
                "hello world!\n",
            ]
            .concat(),
            3,
        );

        let request = Request::request_from_reader(chunk_reader);
        assert!(request.is_ok());

        let request = request?;
        assert_eq!(request.body, "hello world!\n".as_bytes());

        Ok(())
    }
}
