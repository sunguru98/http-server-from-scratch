use std::{
    io::Write,
    net::{TcpListener, TcpStream},
};

use anyhow::Result;
use http_from_scratch::{Headers, Request, Response, ResponseStatusCode};
use sha2::{Digest, Sha256};

pub fn main() -> Result<()> {
    let listener = TcpListener::bind(format!("127.0.0.1:{}", 42069))?;

    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            std::thread::spawn(move || {
                if let Err(error) = handle_stream(stream) {
                    eprintln!("Error handling stream: {}", error.to_string())
                }
            });
        }
    }
    Ok(())
}

pub fn respond_400() -> String {
    r#"<html>
  <head>
    <title>400 Bad Request</title>
  </head>
  <body>
    <h1>Bad Request</h1>
    <p>Your request honestly kinda sucked.</p>
  </body>
</html>"#
        .to_string()
}

pub fn respond_500() -> String {
    r#"<html>
  <head>
    <title>500 Internal Server Error</title>
  </head>
  <body>
    <h1>Internal Server Error</h1>
    <p>Okay, you know what? This one is on me.</p>
  </body>
</html>"#
        .to_string()
}

pub fn respond_200() -> String {
    r#"<html>
  <head>
    <title>200 OK</title>
  </head>
  <body>
    <h1>Success!</h1>
    <p>Your request was an absolute banger.</p>
  </body>
</html>"#
        .to_string()
}

pub fn handle_stream(mut stream: TcpStream) -> Result<()> {
    let request = Request::request_from_reader(&mut stream)?;

    let request_target = request.request_line.request_target.as_str();
    let (body, status_code) = match request_target {
        "/yourproblem" => (respond_400(), ResponseStatusCode::BadRequest),
        "/myproblem" => (respond_500(), ResponseStatusCode::InternalServerError),
        _ => (respond_200(), ResponseStatusCode::Ok),
    };

    let mut headers = Response::get_default_headers(body.len(), "text/html");

    if request_target.starts_with("/httpbin/") {
        match reqwest::blocking::get(format!(
            "https://httpbin.org/{}",
            &request_target["/httpbin/".len()..]
        )) {
            Ok(res) => {
                headers.replace("Content-Type", "text/plain");
                headers.delete("Content-Length");
                headers.set("Transfer-Encoding", "chunked");
                headers.set("Trailer", "X-Content-SHA256");
                headers.set("Trailer", "X-Content-Length");

                Response::write(&mut stream, ResponseStatusCode::Ok)?;
                Response::write_headers(&mut stream, headers)?;

                let response_bytes = res.bytes()?;
                for chunk in response_bytes.chunks(32) {
                    stream.write(format!("{:x}\r\n", chunk.len()).as_bytes())?;
                    stream.write(chunk)?;
                    stream.write(b"\r\n")?;
                }

                stream.write(b"0\r\n")?;

                let mut trailer = Headers::new();
                trailer.set(
                    "X-Content-SHA256",
                    &hex::encode(Sha256::digest(&response_bytes)),
                );
                trailer.set("X-Content-Length", &response_bytes.len().to_string());
                Response::write_headers(&mut stream, trailer)?;

                return Ok(());
            }
            Err(_) => {
                Response::write(&mut stream, ResponseStatusCode::InternalServerError)?;
                Response::write_headers(&mut stream, headers)?;
                stream.write(&respond_500().as_bytes())?;
                return Ok(());
            }
        }
    } else if request_target.starts_with("/video") {
        let video = std::fs::read("assets/vim.mp4")?;
        headers.replace("Content-Type", "video/mp4");
        headers.replace("Content-Length", &video.len().to_string());

        Response::write(&mut stream, ResponseStatusCode::Ok)?;
        Response::write_headers(&mut stream, headers)?;
        stream.write(&video)?;

        return Ok(());
    } else {
        Response::write(&mut stream, status_code)?;
        Response::write_headers(&mut stream, headers)?;
        stream.write(body.as_bytes())?;

        return Ok(());
    }
}
