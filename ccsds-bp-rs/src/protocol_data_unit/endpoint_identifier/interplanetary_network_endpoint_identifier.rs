use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
use crate::protocol_data_unit::endpoint_identifier::NODE_NUMBER_DELIMITER;
use crate::protocol_data_unit::endpoint_identifier::NODE_NUMBER_MINIMUM;
use crate::protocol_data_unit::endpoint_identifier::SCHEME_NAME_IPN;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;

/// RFC 6260 - 2.1 Constraints
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InterplanetaryNetworkEndpointIdentifier {
    pub node_number: u64,
    pub service_number: u64,
}

impl InterplanetaryNetworkEndpointIdentifier {
    /// RFC 6260 - 2.1 Constraints
    pub fn new(node_number: u64, service_number: u64) -> Result<Self, EndpointIdentifierError> {
        if node_number < NODE_NUMBER_MINIMUM {
            return Err(EndpointIdentifierError::InvalidNodeNumber);
        }

        Ok(Self { node_number, service_number })
    }

    /// RFC 6260 - 2.1 Constraints
    pub fn from_endpoint_identifier(endpoint_identifier: &EndpointIdentifier) -> Result<Self, EndpointIdentifierError> {
        if endpoint_identifier.scheme_name != SCHEME_NAME_IPN {
            return Err(EndpointIdentifierError::InvalidSchemeName);
        }

        let scheme_specific_part = endpoint_identifier.scheme_specific_part;

        match scheme_specific_part.iter().position(|octet| *octet == NODE_NUMBER_DELIMITER) {
            Some(node_number_end) => {
                let service_number_start = node_number_end + 1;

                let node_number = match decode_number(&scheme_specific_part[..node_number_end]) {
                    Ok(node_number) => node_number,
                    Err(error) => return Err(error),
                };

                let service_number = match decode_number(&scheme_specific_part[service_number_start..]) {
                    Ok(service_number) => service_number,
                    Err(error) => return Err(error),
                };

                Self::new(node_number, service_number)
            },
            None => Err(EndpointIdentifierError::InvalidSchemeSpecificPart),
        }
    }

    /// RFC 6260 - 2.1 Constraints
    pub fn scheme_specific_part_length(&self) -> usize {
        number_length(self.node_number) + 1 + number_length(self.service_number)
    }

    /// RFC 6260 - 2.1 Constraints
    pub fn encode_scheme_specific_part(&self, buffer: &mut [u8]) -> Result<usize, EndpointIdentifierError> {
        if buffer.len() < self.scheme_specific_part_length() {
            return Err(EndpointIdentifierError::InvalidLength);
        }

        let node_number_start = 0;
        let node_number_end = node_number_start + number_length(self.node_number);
        let service_number_start = node_number_end + 1;
        let service_number_end = service_number_start + number_length(self.service_number);

        encode_number(self.node_number, &mut buffer[node_number_start..node_number_end]);
        buffer[node_number_end] = NODE_NUMBER_DELIMITER;
        encode_number(self.service_number, &mut buffer[service_number_start..service_number_end]);

        Ok(service_number_end)
    }
}

fn decode_number(digits: &[u8]) -> Result<u64, EndpointIdentifierError> {
    if digits.is_empty() {
        return Err(EndpointIdentifierError::InvalidSchemeSpecificPart);
    }

    let mut number = 0u64;

    for digit in digits {
        if !digit.is_ascii_digit() {
            return Err(EndpointIdentifierError::InvalidSchemeSpecificPart);
        }

        let digit_value = u64::from(digit - b'0');

        number = match number.checked_mul(10) {
            Some(shifted_number) => match shifted_number.checked_add(digit_value) {
                Some(accumulated_number) => accumulated_number,
                None => return Err(EndpointIdentifierError::InvalidSchemeSpecificPart),
            },
            None => return Err(EndpointIdentifierError::InvalidSchemeSpecificPart),
        };
    }

    Ok(number)
}

fn number_length(number: u64) -> usize {
    let mut number_length = 1;
    let mut remainder = number / 10;

    while remainder > 0 {
        number_length += 1;
        remainder /= 10;
    }

    number_length
}

fn encode_number(number: u64, buffer: &mut [u8]) {
    let mut remainder = number;

    for octet in buffer.iter_mut().rev() {
        let digit = (remainder % 10) as u8;

        *octet = b'0' + digit;
        remainder /= 10;
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
    use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;

    #[test]
    fn parses_the_example() {
        let endpoint_identifier = EndpointIdentifier::decode(b"ipn:9.37").unwrap();

        assert_eq!(InterplanetaryNetworkEndpointIdentifier::from_endpoint_identifier(&endpoint_identifier), Ok(InterplanetaryNetworkEndpointIdentifier::new(9, 37).unwrap()));
    }

    #[test]
    fn encodes_the_scheme_specific_part() {
        let mut buffer = [0u8; 48];
        let interplanetary_network_endpoint_identifier = InterplanetaryNetworkEndpointIdentifier::new(u64::MAX, 0).unwrap();

        assert_eq!(interplanetary_network_endpoint_identifier.scheme_specific_part_length(), 22);
        assert_eq!(interplanetary_network_endpoint_identifier.encode_scheme_specific_part(&mut buffer), Ok(22));
        assert_eq!(&buffer[..22], b"18446744073709551615.0");
    }

    #[test]
    fn rejects_node_number_zero() {
        assert_eq!(InterplanetaryNetworkEndpointIdentifier::new(0, 1), Err(EndpointIdentifierError::InvalidNodeNumber));
        assert_eq!(
            InterplanetaryNetworkEndpointIdentifier::from_endpoint_identifier(&EndpointIdentifier::decode(b"ipn:0.1").unwrap()),
            Err(EndpointIdentifierError::InvalidNodeNumber)
        );
    }

    #[test]
    fn rejects_malformed_scheme_specific_parts() {
        let cases: [&[u8]; 6] = [b"ipn:9", b"ipn:.37", b"ipn:9.", b"ipn:9.3a", b"ipn:18446744073709551616.0", b"ipn:-1.0"];

        for case in cases {
            assert_eq!(
                InterplanetaryNetworkEndpointIdentifier::from_endpoint_identifier(&EndpointIdentifier::decode(case).unwrap()),
                Err(EndpointIdentifierError::InvalidSchemeSpecificPart)
            );
        }
    }

    #[test]
    fn rejects_other_schemes() {
        assert_eq!(
            InterplanetaryNetworkEndpointIdentifier::from_endpoint_identifier(&EndpointIdentifier::null()),
            Err(EndpointIdentifierError::InvalidSchemeName)
        );
    }
}
