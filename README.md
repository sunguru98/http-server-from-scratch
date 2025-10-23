# HTTP Server From Scratch in Rust

> A hands‑on implementation of the HTTP/1.1 protocol and server internals — adapted from the course “Learn the HTTP Protocol in Go” (Boot.dev) and accompanying YouTube video.

## Project Description

This repository contains my implementation of a minimal HTTP/1.1 server built from first principles in **Rust**. The original course by Boot.dev and the associated YouTube tutorial demonstrated this project in Go; I reimplemented it in Rust to understand low-level networking, protocol design, and ownership semantics in a systems language.

## Course Reference

- **Video:** [Learn HTTP by Building a Web Server from Scratch](https://www.youtube.com/watch?v=FknTw9bJsXM)
- **Boot.dev Course:** [Learn the HTTP Protocol in Go](https://www.boot.dev/lessons/b0cebf37-7151-48db-ad8a-0f9399f94c58)

## Topics Covered

The course covered foundational HTTP and networking concepts, which I translated into Rust equivalents:

- Understanding byte streams and the TCP transport layer
- Opening and accepting TCP connections manually
- Reading and parsing HTTP request lines (method, path, version)
- Parsing headers and request bodies (Content-Length, chunked transfer)
- Building and writing HTTP responses (status line, headers, body)
- Implementing chunked encoding and streaming responses
- Handling persistent connections and connection closure
- Error handling and malformed request detection
- Structuring a simple router or handler layer

By writing this in Rust, I reinforced the following:

- Using `TcpListener` and `TcpStream` for socket operations
- Buffer management and incremental parsing
- Building protocol abstractions with type safety

## Repository Structure

```txt
http-server-from-scratch/
├── Cargo.toml
├── Cargo.lock
├── .gitignore
├── messages.txt
└── src/
    ├── lib.rs
    └── bin/
        ├── http_server.rs
        ├── tcp_listener.rs
        ├── chunk_reader.rs
        ├── headers.rs
        ├── request.rs
        └── response.rs
```

### Key Components

- **lib.rs** — Contains shared logic and definitions used across binaries.
- **http_server.rs** — Main executable that ties all components together to run the HTTP server.
- **tcp_listener.rs** — Handles TCP socket setup, incoming connections, and stream reading.
- **chunk_reader.rs** — Implements parsing logic for chunked transfer encoding.
- **headers.rs** — Defines structures and helpers for parsing and managing HTTP headers.
- **request.rs** — Parses raw HTTP requests into structured data (method, path, headers, body).
- **response.rs** — Constructs valid HTTP responses and handles writing them to the client.

## Running the Server

1. **Clone the repo:**
   ```bash
   git clone https://github.com/sunguru98/http-server-from-scratch.git
   cd http-server-from-scratch
   ```
2. **Build:**
   ```bash
   cargo build --release
   ```
3. **Run:**
   ```bash
   cargo run --release --bin http_server
   ```
4. **Test:**
   ```bash
   curl http://localhost:42069/
   ```
   You should see a valid HTTP response printed to the terminal or browser.

## Lessons Learned

- How HTTP/1.1 operates at the byte level.
- Constructing valid HTTP responses manually.
- How chunked transfer encoding enables streaming of dynamic content.
- Importance of protocol correctness (line endings, Content-Length, buffering).

## Acknowledgements

- [Boot.dev](https://www.boot.dev) for the original Go-based HTTP course.
- [ThePrimeagen](https://www.youtube.com/@ThePrimeagen) for the companion video walkthrough.

## License

MIT License © 2025 Sundeep Charan Ramkumar

---

*This project serves as a bridge between protocol theory and practical systems programming, showing how even simple network servers can reveal the inner workings of the web.*
