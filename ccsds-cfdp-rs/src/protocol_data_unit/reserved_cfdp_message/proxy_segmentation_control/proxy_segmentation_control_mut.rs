pub use crate::protocol_data_unit::reserved_cfdp_message::proxy_segmentation_control::ProxySegmentationControlError;

use crate::protocol_data_unit::reserved_cfdp_message::proxy_segmentation_control::PROXY_SEGMENTATION_CONTROL_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::proxy_segmentation_control::RecordBoundaries;

/// CCSDS 727.0-B-5 - 6.2.3.8 Proxy Segmentation Control
pub struct ProxySegmentationControlMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> ProxySegmentationControlMut<'a> {
    /// CCSDS 727.0-B-5 - 6.2.3.8 Proxy Segmentation Control
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, ProxySegmentationControlError> {
        if buffer.len() != PROXY_SEGMENTATION_CONTROL_LENGTH {
            return Err(ProxySegmentationControlError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.2.3.8 Proxy Segmentation Control
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.2.3.8 Proxy Segmentation Control
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn set_segmentation_control(&mut self, segmentation_control: RecordBoundaries) {
        self.buffer[0] = (self.buffer[0] & 0b1111_1110) | u8::from(segmentation_control);
    }

    /// CCSDS 727.0-B-5 - 6.2.3.8 Proxy Segmentation Control
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_segmentation_control::ProxySegmentationControlError;
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_segmentation_control::RecordBoundaries;
    use crate::protocol_data_unit::reserved_cfdp_message::proxy_segmentation_control::proxy_segmentation_control_mut::ProxySegmentationControlMut;

    const OCTETS: [u8; 1] = [0x01];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let proxy_segmentation_control = ProxySegmentationControlMut::new(&mut buffer).unwrap();

        assert_eq!(proxy_segmentation_control.buffer(), &OCTETS);
        assert_eq!(proxy_segmentation_control.spare(), 0);
        assert_eq!(proxy_segmentation_control.segmentation_control(), RecordBoundaries::NotRespected);
        assert_eq!(proxy_segmentation_control.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&mut [u8], ProxySegmentationControlError); 1] = [
            (&mut [2], ProxySegmentationControlError::InvalidSpare),
        ];

        for (buffer, expected) in cases {
            assert_eq!(ProxySegmentationControlMut::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(ProxySegmentationControlMut::new(&mut [0u8; 0]).err(), Some(ProxySegmentationControlError::InvalidLength));
        assert_eq!(ProxySegmentationControlMut::new(&mut [0u8; 2]).err(), Some(ProxySegmentationControlError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 1];
        let mut proxy_segmentation_control = ProxySegmentationControlMut::new(&mut buffer).unwrap();

        proxy_segmentation_control.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(proxy_segmentation_control.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 1];
        let mut proxy_segmentation_control = ProxySegmentationControlMut::new(&mut buffer).unwrap();

        proxy_segmentation_control.set_segmentation_control(RecordBoundaries::NotRespected);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_buffer_mut_outlives_view() {
        let mut buffer = OCTETS;
        let octets = ProxySegmentationControlMut::new(&mut buffer).unwrap().into_buffer_mut();

        assert_eq!(octets, &OCTETS);
    }
}
