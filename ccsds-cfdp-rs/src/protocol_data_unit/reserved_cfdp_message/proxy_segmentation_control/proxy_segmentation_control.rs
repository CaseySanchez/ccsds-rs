pub use crate::protocol_data_unit::reserved_cfdp_message::proxy_segmentation_control::ProxySegmentationControlError;

use crate::protocol_data_unit::reserved_cfdp_message::proxy_segmentation_control::PROXY_SEGMENTATION_CONTROL_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_segmentation_control::RecordBoundaries;

/// CCSDS 727.0-B-5 - 6.2.3.8 Proxy Segmentation Control
pub struct ProxySegmentationControl<'a> {
    buffer: &'a [u8],
}

impl<'a> ProxySegmentationControl<'a> {
    /// CCSDS 727.0-B-5 - 6.2.3.8 Proxy Segmentation Control
    pub fn new(buffer: &'a [u8]) -> Result<Self, ProxySegmentationControlError> {
        if buffer.len() != PROXY_SEGMENTATION_CONTROL_LENGTH {
            return Err(ProxySegmentationControlError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.2.3.8 Proxy Segmentation Control
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.2.3.8 Proxy Segmentation Control
    pub fn validate(&self) -> Result<(), ProxySegmentationControlError> {
        if self.spare() != 0 {
            return Err(ProxySegmentationControlError::InvalidSpare);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.2.3.8 Proxy Segmentation Control
    pub fn spare(&self) -> u8 {
        let mut spare = 0u8;

        spare |= (self.buffer[0] & 0b1111_1110) >> 1;

        spare
    }

    /// CCSDS 727.0-B-5 - 6.2.3.8 Proxy Segmentation Control
    pub fn segmentation_control(&self) -> RecordBoundaries {
        let mut segmentation_control = 0u8;

        segmentation_control |= self.buffer[0] & 0b0000_0001;

        match RecordBoundaries::try_from(segmentation_control) {
            Ok(segmentation_control) => segmentation_control,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 6.2.3.8 Proxy Segmentation Control
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_segmentation_control::ProxySegmentationControlError;
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_segmentation_control::RecordBoundaries;
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_segmentation_control::proxy_segmentation_control::ProxySegmentationControl;

    const OCTETS: [u8; 1] = [0x01];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let proxy_segmentation_control = ProxySegmentationControl::new(&buffer).unwrap();

        assert_eq!(proxy_segmentation_control.buffer(), &OCTETS);
        assert_eq!(proxy_segmentation_control.spare(), 0);
        assert_eq!(proxy_segmentation_control.segmentation_control(), RecordBoundaries::NotRespected);
        assert_eq!(proxy_segmentation_control.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&[u8], ProxySegmentationControlError); 1] = [
            (&[2], ProxySegmentationControlError::InvalidSpare),
        ];

        for (buffer, expected) in cases {
            assert_eq!(ProxySegmentationControl::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(ProxySegmentationControl::new(&[0u8; 0]).err(), Some(ProxySegmentationControlError::InvalidLength));
        assert_eq!(ProxySegmentationControl::new(&[0u8; 2]).err(), Some(ProxySegmentationControlError::InvalidLength));
    }

    #[test]
    fn into_buffer_outlives_view() {
        let buffer = OCTETS;
        let octets = ProxySegmentationControl::new(&buffer).unwrap().into_buffer();

        assert_eq!(octets, &OCTETS);
    }
}
