use std::net::{TcpListener, TcpStream};

use anyhow::{Context, Result};
use http_from_scratch::Request;

fn main() -> Result<()> {
    let listener = TcpListener::bind("127.0.0.1:42069")?;

    loop {
        let (stream, _) = listener.accept()?;

        std::thread::spawn(move || {
            if let Err(e) = handle_request(stream) {
                eprintln!("Error handling client connection: {}", e.to_string())
            }
        });
    }
}

pub fn handle_request(stream: TcpStream) -> Result<()> {
    let request = Request::request_from_reader(stream)?;
    println!("Request line:");
    println!("- Method: {}", request.request_line.method);
    println!("- Target: {}", request.request_line.request_target);
    println!("- Version: {}", request.request_line.version);
    println!("Headers:");
    for (name, value) in request.headers.0 {
        println!("- {name}: {value}");
    }
    println!("Body:");
    println!(
        "{}",
        String::from_utf8(request.body).context("Failed to convert to string")?
    );

    Ok(())
}
