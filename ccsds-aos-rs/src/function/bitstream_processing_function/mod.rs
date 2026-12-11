pub mod bitstream_processing_function;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitstreamProcessingFunctionError {
    InvalidBitstreamProtocolDataUnitLength,
    InvalidIdlePattern,
    InvalidNumberOfBits,
}
