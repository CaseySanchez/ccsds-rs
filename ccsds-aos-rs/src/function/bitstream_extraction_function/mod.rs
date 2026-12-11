pub mod bitstream_extraction_function;

use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_data_field::bitstream_protocol_data_unit::BitstreamProtocolDataUnitError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitstreamExtractionFunctionError {
    InvalidBitstreamDataPointer,
    BitstreamProtocolDataUnitError(BitstreamProtocolDataUnitError),
}

/// CCSDS 732.0-B-5 - 4.3.3.2 Bitstream Extraction Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BitstreamExtractionOutput<'a> {
    pub bitstream_data: &'a [u8],
    pub number_of_bits: usize,
    pub bitstream_data_loss_flag: bool,
}
