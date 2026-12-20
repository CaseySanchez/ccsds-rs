use crate::protocol_data_unit::administrative_record::AdministrativeRecordError;
use crate::protocol_data_unit::administrative_record::fill::Fill;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// CCSDS 734.2-B-1 - D3.2 Aggregate Custody Signal
#[derive(Debug, Clone, Copy)]
pub enum Fills<'a> {
    Encoded(&'a [u8]),
    Decoded(&'a [Fill]),
    CustodyIdentifiers(&'a [u64]),
}

impl<'a> Fills<'a> {
    /// CCSDS 734.2-B-1 - D3.2 Aggregate Custody Signal
    pub fn decode(buffer: &'a [u8]) -> Result<Self, AdministrativeRecordError> {
        let mut fill_count = 0;
        let mut previous_right_edge = None;
        let mut fill_end = 0;

        while fill_end < buffer.len() {
            let fill_start = fill_end;

            match decode_fill(buffer, fill_start, previous_right_edge) {
                Ok((fill, decoded_fill_end)) => {
                    previous_right_edge = fill.right_edge();
                    fill_end = decoded_fill_end;
                    fill_count += 1;
                },
                Err(error) => return Err(error),
            }
        }

        if fill_count == 0 {
            return Err(AdministrativeRecordError::MissingFill);
        }

        Ok(Fills::Encoded(buffer))
    }

    /// CCSDS 734.2-B-1 - D3.2 Aggregate Custody Signal
    pub fn iter(&self) -> FillIterator<'a> {
        FillIterator {
            fills: *self,
            index: 0,
            position: 0,
            previous_right_edge: None,
        }
    }

    /// CCSDS 734.2-B-1 - D3.2 Aggregate Custody Signal
    pub fn validate(&self) -> Result<(), AdministrativeRecordError> {
        let mut fill_count = 0;
        let mut previous_right_edge: Option<u64> = None;

        for fill in self.iter() {
            let right_edge = match fill.right_edge() {
                Some(right_edge) => right_edge,
                None => return Err(AdministrativeRecordError::InvalidFill),
            };

            if let Some(previous_right_edge) = previous_right_edge
                && fill.left_edge < previous_right_edge
            {
                return Err(AdministrativeRecordError::InvalidFill);
            }

            previous_right_edge = Some(right_edge);
            fill_count += 1;
        }

        if fill_count == 0 {
            return Err(AdministrativeRecordError::MissingFill);
        }

        Ok(())
    }

    /// CCSDS 734.2-B-1 - D3.2 Aggregate Custody Signal
    pub fn encoded_length(&self) -> usize {
        let mut encoded_length = 0;
        let mut previous_right_edge = None;

        for fill in self.iter() {
            let edge = match previous_right_edge {
                Some(previous_right_edge) => fill.left_edge.saturating_sub(previous_right_edge),
                None => fill.left_edge,
            };

            encoded_length += SelfDelimitingNumericValue::new(edge).encoded_length() + SelfDelimitingNumericValue::new(fill.length).encoded_length();
            previous_right_edge = fill.right_edge();
        }

        encoded_length
    }

    /// CCSDS 734.2-B-1 - D3.2 Aggregate Custody Signal
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, AdministrativeRecordError> {
        if let Err(error) = self.validate() {
            return Err(error);
        }

        if buffer.len() < self.encoded_length() {
            return Err(AdministrativeRecordError::InvalidLength);
        }

        let mut position = 0;
        let mut previous_right_edge = None;

        for fill in self.iter() {
            let edge = match previous_right_edge {
                Some(previous_right_edge) => fill.left_edge - previous_right_edge,
                None => fill.left_edge,
            };

            for field in [edge, fill.length] {
                let field_start = position;

                position = match SelfDelimitingNumericValue::new(field).encode(&mut buffer[field_start..]) {
                    Ok(field_length) => field_start + field_length,
                    Err(error) => return Err(AdministrativeRecordError::SelfDelimitingNumericValueError(error)),
                };
            }

            previous_right_edge = fill.right_edge();
        }

        Ok(position)
    }
}

impl PartialEq for Fills<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.iter().eq(other.iter())
    }
}

impl Eq for Fills<'_> {}

fn decode_fill(buffer: &[u8], fill_start: usize, previous_right_edge: Option<u64>) -> Result<(Fill, usize), AdministrativeRecordError> {
    let edge_start = fill_start;

    let (edge, edge_length) = match SelfDelimitingNumericValue::decode(&buffer[edge_start..]) {
        Ok(decoded) => decoded,
        Err(error) => return Err(AdministrativeRecordError::SelfDelimitingNumericValueError(error)),
    };

    let edge_end = edge_start + edge_length;

    let length_start = edge_end;

    let (length, length_length) = match SelfDelimitingNumericValue::decode(&buffer[length_start..]) {
        Ok(decoded) => decoded,
        Err(error) => return Err(AdministrativeRecordError::SelfDelimitingNumericValueError(error)),
    };

    let length_end = length_start + length_length;

    let left_edge = match previous_right_edge {
        Some(previous_right_edge) => match previous_right_edge.checked_add(edge.value) {
            Some(left_edge) => left_edge,
            None => return Err(AdministrativeRecordError::InvalidFill),
        },
        None => edge.value,
    };

    let fill = Fill::new(left_edge, length.value);

    if fill.right_edge().is_none() {
        return Err(AdministrativeRecordError::InvalidFill);
    }

    Ok((fill, length_end))
}

/// CCSDS 734.2-B-1 - D3.2 Aggregate Custody Signal
#[derive(Debug, Clone)]
pub struct FillIterator<'a> {
    fills: Fills<'a>,
    index: usize,
    position: usize,
    previous_right_edge: Option<u64>,
}

impl Iterator for FillIterator<'_> {
    type Item = Fill;

    fn next(&mut self) -> Option<Self::Item> {
        match self.fills {
            Fills::Encoded(buffer) => {
                if self.position >= buffer.len() {
                    return None;
                }

                match decode_fill(buffer, self.position, self.previous_right_edge) {
                    Ok((fill, fill_end)) => {
                        self.position = fill_end;
                        self.previous_right_edge = fill.right_edge();

                        Some(fill)
                    },
                    Err(_) => None,
                }
            },
            Fills::Decoded(fills) => {
                let fill = fills.get(self.index).copied();

                self.index += 1;

                fill
            },
            Fills::CustodyIdentifiers(custody_identifiers) => {
                let left_edge = match custody_identifiers.get(self.index) {
                    Some(left_edge) => *left_edge,
                    None => return None,
                };

                let mut length = 1;

                while custody_identifiers.get(self.index + length as usize).is_some_and(|custody_identifier| left_edge.checked_add(length) == Some(*custody_identifier)) {
                    length += 1;
                }

                self.index += length as usize;

                Some(Fill::new(left_edge, length))
            },
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::administrative_record::AdministrativeRecordError;
    use crate::protocol_data_unit::administrative_record::fill::Fill;
    use crate::protocol_data_unit::administrative_record::fills::Fills;

    #[test]
    fn encodes_and_decodes_fills_relative_to_the_previous_right_edge() {
        let fills = [Fill::new(5, 3), Fill::new(10, 1), Fill::new(200, 2)];
        let mut buffer = [0u8; 16];

        assert_eq!(Fills::Decoded(&fills).encoded_length(), 7);
        assert_eq!(Fills::Decoded(&fills).encode(&mut buffer), Ok(7));
        assert_eq!(&buffer[..7], &[0x05, 0x03, 0x03, 0x01, 0x81, 0x3E, 0x02]);
        assert_eq!(Fills::decode(&buffer[..7]), Ok(Fills::Decoded(&fills)));
    }

    #[test]
    fn groups_contiguous_custody_identifiers_into_fills() {
        let custody_identifiers = [5, 6, 7, 10, 200, 201];

        assert_eq!(Fills::CustodyIdentifiers(&custody_identifiers), Fills::Decoded(&[Fill::new(5, 3), Fill::new(10, 1), Fill::new(200, 2)]));
        assert_eq!(Fills::CustodyIdentifiers(&custody_identifiers).encoded_length(), 7);
    }

    #[test]
    fn rejects_no_fills() {
        assert_eq!(Fills::decode(&[]), Err(AdministrativeRecordError::MissingFill));
        assert_eq!(Fills::Decoded(&[]).validate(), Err(AdministrativeRecordError::MissingFill));
    }

    #[test]
    fn rejects_empty_and_unordered_fills() {
        let mut buffer = [0u8; 16];

        assert_eq!(Fills::decode(&[0x05, 0x00]), Err(AdministrativeRecordError::InvalidFill));
        assert_eq!(Fills::Decoded(&[Fill::new(5, 3), Fill::new(6, 1)]).encode(&mut buffer), Err(AdministrativeRecordError::InvalidFill));
    }
}
