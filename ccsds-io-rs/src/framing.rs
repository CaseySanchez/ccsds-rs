use core::convert::Infallible;

/// The length of a data unit, as determined from its first octets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataUnitLength {
    /// At least this many octets of the data unit are needed to determine its length.
    Incomplete(usize),
    /// The data unit is this many octets long.
    Complete(usize),
}

/// Determines where each data unit in an octet stream ends.
pub trait Framing {
    type Error;

    /// The fewest octets from which the length of any data unit can be determined.
    fn minimum_buffer_length(&self) -> usize;

    /// Determines the length of the data unit whose first octets are `octets`.
    fn data_unit_length(&self, octets: &[u8]) -> Result<DataUnitLength, Self::Error>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixedLengthFramingError {
    /// The data unit length is zero.
    InvalidLength,
}

/// Frames data units that all have the same length (e.g., transfer frames of a fixed length).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedLengthFraming {
    data_unit_length: usize,
}

impl FixedLengthFraming {
    pub fn new(data_unit_length: usize) -> Result<Self, FixedLengthFramingError> {
        if data_unit_length == 0 {
            return Err(FixedLengthFramingError::InvalidLength);
        }

        Ok(Self { data_unit_length })
    }
}

impl Framing for FixedLengthFraming {
    type Error = Infallible;

    fn minimum_buffer_length(&self) -> usize {
        0
    }

    fn data_unit_length(&self, _octets: &[u8]) -> Result<DataUnitLength, Self::Error> {
        Ok(DataUnitLength::Complete(self.data_unit_length))
    }
}

#[cfg(test)]
mod test {
    use crate::framing::DataUnitLength;
    use crate::framing::FixedLengthFraming;
    use crate::framing::FixedLengthFramingError;
    use crate::framing::Framing;

    #[test]
    fn rejects_zero_length() {
        assert_eq!(FixedLengthFraming::new(0), Err(FixedLengthFramingError::InvalidLength));
    }

    #[test]
    fn determines_fixed_length() {
        let fixed_length_framing = match FixedLengthFraming::new(4) {
            Ok(fixed_length_framing) => fixed_length_framing,
            Err(error) => panic!("invalid length: {:?}", error),
        };

        assert_eq!(fixed_length_framing.minimum_buffer_length(), 0);
        assert_eq!(fixed_length_framing.data_unit_length(&[]), Ok(DataUnitLength::Complete(4)));
        assert_eq!(fixed_length_framing.data_unit_length(&[1, 2]), Ok(DataUnitLength::Complete(4)));
    }
}
