pub mod proxy_segmentation_control;
pub mod proxy_segmentation_control_mut;

use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::SegmentationControl;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProxySegmentationControlError {
    InvalidLength,
    InvalidSpare,
}

pub const PROXY_SEGMENTATION_CONTROL_LENGTH: usize = 1;

pub const RECORD_BOUNDARIES_RESPECTED: u8 = 0;
pub const RECORD_BOUNDARIES_NOT_RESPECTED: u8 = 1;

/// CCSDS 727.0-B-5 - 6.2.3.8 Proxy Segmentation Control
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordBoundaries {
    Respected,
    NotRespected,
}

impl TryFrom<u8> for RecordBoundaries {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 6.2.3.8 Proxy Segmentation Control
    fn try_from(record_boundaries: u8) -> Result<Self, Self::Error> {
        match record_boundaries {
            RECORD_BOUNDARIES_RESPECTED => Ok(RecordBoundaries::Respected),
            RECORD_BOUNDARIES_NOT_RESPECTED => Ok(RecordBoundaries::NotRespected),
            _ => Err(record_boundaries),
        }
    }
}

impl From<RecordBoundaries> for u8 {
    /// CCSDS 727.0-B-5 - 6.2.3.8 Proxy Segmentation Control
    fn from(record_boundaries: RecordBoundaries) -> u8 {
        match record_boundaries {
            RecordBoundaries::Respected => RECORD_BOUNDARIES_RESPECTED,
            RecordBoundaries::NotRespected => RECORD_BOUNDARIES_NOT_RESPECTED,
        }
    }
}

impl From<SegmentationControl> for RecordBoundaries {
    /// CCSDS 727.0-B-5 - 6.2.3.8 Proxy Segmentation Control
    fn from(segmentation_control: SegmentationControl) -> Self {
        match segmentation_control {
            SegmentationControl::RecordBoundariesPreserved => RecordBoundaries::Respected,
            SegmentationControl::RecordBoundariesNotPreserved => RecordBoundaries::NotRespected,
        }
    }
}

impl From<RecordBoundaries> for SegmentationControl {
    /// CCSDS 727.0-B-5 - 6.2.3.8 Proxy Segmentation Control
    fn from(record_boundaries: RecordBoundaries) -> Self {
        match record_boundaries {
            RecordBoundaries::Respected => SegmentationControl::RecordBoundariesPreserved,
            RecordBoundaries::NotRespected => SegmentationControl::RecordBoundariesNotPreserved,
        }
    }
}
