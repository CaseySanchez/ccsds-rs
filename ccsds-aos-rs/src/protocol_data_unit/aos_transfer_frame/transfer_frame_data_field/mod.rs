pub mod multiplexing_protocol_data_unit;
pub mod bitstream_protocol_data_unit;
pub mod transfer_frame_data_field;
pub mod transfer_frame_data_field_mut;
pub mod linear_feedback_shift_register;

/// CCSDS 732.0-B-5 - 4.1.4.1 Overview
pub const LINEAR_FEEDBACK_SHIFT_REGISTER_SEED: u32 = 0xFFFF_FFFF;
