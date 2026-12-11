pub mod bitstream_data;
pub mod bitstream_data_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitstreamDataError {
    InvalidNumberOfBits,
}
