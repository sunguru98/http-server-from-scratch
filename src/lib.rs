pub mod chunk_reader;
pub mod headers;
pub mod request;
pub mod response;

pub use chunk_reader::*;
pub use headers::*;
pub use request::*;
pub use response::*;

pub const SEPERATOR: &str = "\r\n";
