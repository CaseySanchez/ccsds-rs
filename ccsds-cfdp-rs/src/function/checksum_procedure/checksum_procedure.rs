/// CCSDS 727.0-B-5 - 4.2.2.3 Checksum Computation Procedure
pub const CHECKSUM_TYPE_MODULAR: u8 = 0;

/// CCSDS 727.0-B-5 - 4.2.2.4 Checksum Computation Procedure
pub const CHECKSUM_TYPE_NULL: u8 = 15;

/// CCSDS 727.0-B-5 - 4.2 Checksum Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChecksumProcedure;

impl ChecksumProcedure {
    /// CCSDS 727.0-B-5 - 4.2.2.2 Checksum Computation Procedure
    pub fn is_available(&self, checksum_type: u8) -> bool {
        matches!(checksum_type, CHECKSUM_TYPE_MODULAR | CHECKSUM_TYPE_NULL)
    }

    /// CCSDS 727.0-B-5 - 4.2.5 Modular Checksum
    pub fn compute(&self, checksum_type: u8, file_checksum: u32, offset: u64, file_data: &[u8]) -> u32 {
        if checksum_type == CHECKSUM_TYPE_NULL {
            return 0;
        }

        let mut file_checksum = file_checksum;
        let mut octet_index = (offset % 4) as u32;

        for octet in file_data {
            file_checksum = file_checksum.wrapping_add(u32::from(*octet) << (24 - 8 * octet_index));
            octet_index = (octet_index + 1) % 4;
        }

        file_checksum
    }
}

#[cfg(test)]
mod test {
    use crate::function::checksum_procedure::checksum_procedure::CHECKSUM_TYPE_MODULAR;
    use crate::function::checksum_procedure::checksum_procedure::CHECKSUM_TYPE_NULL;
    use crate::function::checksum_procedure::checksum_procedure::ChecksumProcedure;

    #[test]
    fn computes_modular_checksum_in_any_order() {
        let file_data = [0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E];

        assert_eq!(ChecksumProcedure.compute(CHECKSUM_TYPE_MODULAR, 0, 0, &file_data), 0x181C_2015);

        let mut file_checksum = 0;

        for (offset, length) in [(0, 6), (12, 3), (6, 6)] {
            file_checksum = ChecksumProcedure.compute(CHECKSUM_TYPE_MODULAR, file_checksum, offset as u64, &file_data[offset..offset + length]);
        }

        assert_eq!(file_checksum, 0x181C_2015);
    }

    #[test]
    fn discards_carry() {
        assert_eq!(ChecksumProcedure.compute(CHECKSUM_TYPE_MODULAR, 0, 0, &[0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 2]), 1);
    }

    #[test]
    fn computes_null_checksum() {
        assert_eq!(ChecksumProcedure.compute(CHECKSUM_TYPE_NULL, 7, 0, &[1, 2, 3]), 0);
    }

    #[test]
    fn reports_available_checksum_types() {
        for checksum_type in 0..16 {
            assert_eq!(ChecksumProcedure.is_available(checksum_type), checksum_type == 0 || checksum_type == 15);
        }
    }
}
