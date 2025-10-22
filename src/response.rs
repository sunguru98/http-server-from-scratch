use std::io::Write;

use anyhow::Result;

use crate::Headers;

#[derive(Debug)]
pub struct Response {
    pub headers: Headers,
    pub status_code: ResponseStatusCode,
}

#[derive(Debug)]
pub enum ResponseStatusCode {
    Ok = 200,
    BadRequest = 400,
    InternalServerError = 500,
}

impl From<usize> for ResponseStatusCode {
    fn from(value: usize) -> Self {
        match value {
            200 => ResponseStatusCode::Ok,
            400 => ResponseStatusCode::BadRequest,
            500 => ResponseStatusCode::InternalServerError,
            _ => panic!("Invalid Response Status Code"),
        }
    }
}

impl Response {
    // pub fn new(status_code: usize) -> Result<Self> {

    // }

    pub fn write<W: Write>(writer: &mut W, status_code: ResponseStatusCode) -> Result<()> {
        let response_bytes: &[u8] = match status_code {
            ResponseStatusCode::Ok => b"HTTP/1.1 200 OK\r\n",
            ResponseStatusCode::BadRequest => b"HTTP/1.1 400 Bad Request\r\n",
            ResponseStatusCode::InternalServerError => b"HTTP/1.1 500 Internal Server\r\n",
        };

        writer.write(response_bytes)?;

        Ok(())
    }

    pub fn get_default_headers(content_length: usize, content_type: &str) -> Headers {
        let mut headers = Headers::new();
        headers.set("Content-Length", &content_length.to_string());
        headers.set("Connection", "close");
        headers.set("Content-Type", content_type);

        headers
    }

    pub fn write_headers<W: Write>(writer: &mut W, headers: Headers) -> Result<()> {
        for (name, value) in headers.0 {
            let header_string = format!("{}: {}\r\n", &name, &value);
            writer.write(header_string.as_bytes())?;
        }
        writer.write(b"\r\n")?;

        Ok(())
    }
}
