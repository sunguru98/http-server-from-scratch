use std::io::Read;

#[derive(Debug, Clone, Default)]
pub struct ChunkReader {
    pub data: String,
    pub num_bytes_per_read: usize,
    pub position: usize,
}

impl ChunkReader {
    pub fn new(data: String, num_bytes: usize) -> Self {
        Self {
            data,
            num_bytes_per_read: num_bytes,
            position: 0,
        }
    }
}

impl Read for ChunkReader {
    fn read(&mut self, bytes: &mut [u8]) -> std::io::Result<usize> {
        if self.position >= self.data.len() {
            return Ok(0);
        }

        let end_index = usize::min(self.position + self.num_bytes_per_read, self.data.len());
        let source = &self.data.as_bytes()[self.position..end_index];
        let number_of_bytes_copied = source.len().min(bytes.len());

        bytes[..number_of_bytes_copied].copy_from_slice(&source[..number_of_bytes_copied]);

        self.position += number_of_bytes_copied;

        Ok(number_of_bytes_copied)
    }
}
