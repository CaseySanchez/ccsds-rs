use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::CODE_GENERATOR_POLYNOMIAL;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::CODEWORD_SYMBOLS;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FIELD_GENERATOR_POLYNOMIAL;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FIRST_ROOT_EXPONENT;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::PARITY_SYMBOLS;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::SYMBOL_ERROR_CORRECTION_CAPABILITY;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::SYSTEMATIC_SYMBOLS;

pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FrameHeaderErrorControlError;

/// Number of nonzero elements of $GF(2^4)$.
const MULTIPLICATIVE_ORDER: u32 = 15;

/// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
pub struct ReedSolomonCode;

impl ReedSolomonCode {
    /// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
    pub fn encode(systematic_symbols: &[u8; SYSTEMATIC_SYMBOLS]) -> [u8; PARITY_SYMBOLS] {
        let mut parity_symbols = [0u8; PARITY_SYMBOLS];

        for systematic_symbol in systematic_symbols {
            let feedback = (systematic_symbol & 0b1111) ^ parity_symbols[0];

            for index in 0..PARITY_SYMBOLS - 1 {
                parity_symbols[index] = parity_symbols[index + 1] ^ Self::multiply(feedback, CODE_GENERATOR_POLYNOMIAL[index + 1]);
            }

            parity_symbols[PARITY_SYMBOLS - 1] = Self::multiply(feedback, CODE_GENERATOR_POLYNOMIAL[PARITY_SYMBOLS]);
        }

        parity_symbols
    }

    /// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
    pub fn decode(codeword: &mut [u8; CODEWORD_SYMBOLS]) -> Result<usize, FrameHeaderErrorControlError> {
        let syndromes = Self::syndromes(codeword);

        if syndromes == [0u8; PARITY_SYMBOLS] {
            return Ok(0);
        }

        // Newton identities: $T_{k+2} + \Lambda_1 T_{k+1} + \Lambda_2 T_k = 0$ with $T_k = S_{6+k}$.
        let determinant = Self::multiply(syndromes[0], syndromes[2]) ^ Self::multiply(syndromes[1], syndromes[1]);

        let (error_locator_1, error_locator_2, number_of_errors) = if determinant != 0 {
            let error_locator_2 = Self::divide(Self::multiply(syndromes[2], syndromes[2]) ^ Self::multiply(syndromes[1], syndromes[3]), determinant);
            let error_locator_1 = Self::divide(Self::multiply(syndromes[0], syndromes[3]) ^ Self::multiply(syndromes[1], syndromes[2]), determinant);

            (error_locator_1, error_locator_2, SYMBOL_ERROR_CORRECTION_CAPABILITY)
        } else {
            if syndromes[0] == 0 {
                return Err(FrameHeaderErrorControlError::UncorrectableErrors);
            }

            let error_locator_1 = Self::divide(syndromes[1], syndromes[0]);

            if Self::multiply(error_locator_1, syndromes[1]) != syndromes[2] || Self::multiply(error_locator_1, syndromes[2]) != syndromes[3] {
                return Err(FrameHeaderErrorControlError::UncorrectableErrors);
            }

            (error_locator_1, 0, 1)
        };

        let mut error_positions = [0u32; SYMBOL_ERROR_CORRECTION_CAPABILITY];
        let mut number_of_roots = 0usize;

        for position in 0..MULTIPLICATIVE_ORDER {
            let inverse_locator = Self::power(Self::alpha(position), MULTIPLICATIVE_ORDER - 1);
            let evaluation = 1 ^ Self::multiply(error_locator_1, inverse_locator) ^ Self::multiply(error_locator_2, Self::multiply(inverse_locator, inverse_locator));

            if evaluation == 0 {
                if number_of_roots == number_of_errors || position >= CODEWORD_SYMBOLS as u32 {
                    return Err(FrameHeaderErrorControlError::UncorrectableErrors);
                }

                error_positions[number_of_roots] = position;
                number_of_roots += 1;
            }
        }

        if number_of_roots != number_of_errors {
            return Err(FrameHeaderErrorControlError::UncorrectableErrors);
        }

        let error_locator_value_1 = Self::alpha(error_positions[0]);
        let error_locator_value_2 = Self::alpha(error_positions[1]);

        // Error values $Y'_i = Y_i X_i^6$ from $T_0 = \sum Y'_i$ and $T_1 = \sum Y'_i X_i$.
        let mut error_values = [0u8; SYMBOL_ERROR_CORRECTION_CAPABILITY];

        if number_of_errors == 1 {
            error_values[0] = syndromes[0];
        } else {
            error_values[0] = Self::divide(syndromes[1] ^ Self::multiply(syndromes[0], error_locator_value_2), error_locator_value_1 ^ error_locator_value_2);
            error_values[1] = syndromes[0] ^ error_values[0];
        }

        for index in 0..number_of_errors {
            let error_position = error_positions[index];
            let error_value = Self::divide(error_values[index], Self::power(Self::alpha(error_position), FIRST_ROOT_EXPONENT));
            let symbol_index = CODEWORD_SYMBOLS - 1 - error_position as usize;

            codeword[symbol_index] ^= error_value;
        }

        if Self::syndromes(codeword) != [0u8; PARITY_SYMBOLS] {
            return Err(FrameHeaderErrorControlError::UncorrectableErrors);
        }

        Ok(number_of_errors)
    }

    /// Evaluates $S_j = c(\alpha^j)$ for $j = 6, \ldots, 9$.
    fn syndromes(codeword: &[u8; CODEWORD_SYMBOLS]) -> [u8; PARITY_SYMBOLS] {
        let mut syndromes = [0u8; PARITY_SYMBOLS];

        for (index, syndrome) in syndromes.iter_mut().enumerate() {
            let root = Self::alpha(FIRST_ROOT_EXPONENT + index as u32);

            for symbol in codeword {
                *syndrome = Self::multiply(*syndrome, root) ^ (symbol & 0b1111);
            }
        }

        syndromes
    }

    /// Returns $\alpha^{exponent}$.
    fn alpha(exponent: u32) -> u8 {
        Self::power(0b0010, exponent % MULTIPLICATIVE_ORDER)
    }

    /// Returns $a^{exponent}$ in $GF(2^4)$.
    fn power(a: u8, exponent: u32) -> u8 {
        let mut result = 1u8;

        for _ in 0..exponent {
            result = Self::multiply(result, a);
        }

        result
    }

    /// Returns $a / b$ in $GF(2^4)$, where $b^{-1} = b^{14}$.
    fn divide(a: u8, b: u8) -> u8 {
        Self::multiply(a, Self::power(b, MULTIPLICATIVE_ORDER - 1))
    }

    /// Returns $a b$ in $GF(2^4)$ with $F(x) = x^4 + x + 1$.
    fn multiply(a: u8, b: u8) -> u8 {
        let mut product = 0u8;
        let mut multiplicand = a & 0b1111;
        let mut multiplier = b & 0b1111;

        while multiplier != 0 {
            if multiplier & 1 != 0 {
                product ^= multiplicand;
            }

            multiplicand <<= 1;

            if multiplicand & 0b1_0000 != 0 {
                multiplicand ^= FIELD_GENERATOR_POLYNOMIAL;
            }

            multiplier >>= 1;
        }

        product
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::CODEWORD_SYMBOLS;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FrameHeaderErrorControlError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::reed_solomon_code::ReedSolomonCode;

    fn codeword(systematic_symbols: [u8; 6]) -> [u8; CODEWORD_SYMBOLS] {
        let parity_symbols = ReedSolomonCode::encode(&systematic_symbols);
        let mut codeword = [0u8; CODEWORD_SYMBOLS];

        codeword[..6].copy_from_slice(&systematic_symbols);
        codeword[6..].copy_from_slice(&parity_symbols);

        codeword
    }

    #[test]
    fn matches_field_elements() {
        assert_eq!(ReedSolomonCode::alpha(0), 0b0001);
        assert_eq!(ReedSolomonCode::alpha(1), 0b0010);
        assert_eq!(ReedSolomonCode::alpha(3), 0b1000);
        assert_eq!(ReedSolomonCode::alpha(6), 0b1100);
        assert_eq!(ReedSolomonCode::alpha(7), 0b1011);
        assert_eq!(ReedSolomonCode::alpha(8), 0b0101);
        assert_eq!(ReedSolomonCode::alpha(9), 0b1010);
    }

    #[test]
    fn matches_code_generator_polynomial() {
        let mut product = [0u8; 5];

        product[4] = 1;

        for exponent in 6..10 {
            let root = ReedSolomonCode::alpha(exponent);
            let mut next = [0u8; 5];

            for index in 0..5 {
                next[index] = ReedSolomonCode::multiply(product[index], root);

                if index < 4 {
                    next[index] ^= product[index + 1];
                }
            }

            product = next;
        }

        assert_eq!(product, [0b0001, 0b1000, 0b0010, 0b1000, 0b0001]);
    }

    #[test]
    fn encodes_codewords_with_zero_syndromes() {
        for systematic_symbols in [[0u8; 6], [1, 2, 3, 4, 5, 6], [0xF, 0xE, 0xD, 0xC, 0xB, 0xA], [0x4, 0x0, 0x0, 0x0, 0x0, 0x0]] {
            assert_eq!(ReedSolomonCode::syndromes(&codeword(systematic_symbols)), [0u8; 4]);
        }
    }

    #[test]
    fn accepts_valid_codeword() {
        let mut received = codeword([1, 2, 3, 4, 5, 6]);

        assert_eq!(ReedSolomonCode::decode(&mut received), Ok(0));
        assert_eq!(received, codeword([1, 2, 3, 4, 5, 6]));
    }

    #[test]
    fn corrects_one_symbol_error() {
        let expected = codeword([0x7, 0x3, 0xA, 0x0, 0xF, 0x1]);

        for position in 0..CODEWORD_SYMBOLS {
            for error in 1..16u8 {
                let mut received = expected;

                received[position] ^= error;

                assert_eq!(ReedSolomonCode::decode(&mut received), Ok(1));
                assert_eq!(received, expected);
            }
        }
    }

    #[test]
    fn corrects_two_symbol_errors() {
        let expected = codeword([0x7, 0x3, 0xA, 0x0, 0xF, 0x1]);

        for position_1 in 0..CODEWORD_SYMBOLS {
            for position_2 in position_1 + 1..CODEWORD_SYMBOLS {
                for (error_1, error_2) in [(1u8, 1u8), (0x5, 0xA), (0xF, 0x3), (0x8, 0x8)] {
                    let mut received = expected;

                    received[position_1] ^= error_1;
                    received[position_2] ^= error_2;

                    assert_eq!(ReedSolomonCode::decode(&mut received), Ok(2));
                    assert_eq!(received, expected);
                }
            }
        }
    }

    #[test]
    fn rejects_uncorrectable_errors() {
        let expected = codeword([0x7, 0x3, 0xA, 0x0, 0xF, 0x1]);
        let mut uncorrectable = 0usize;

        for position_1 in 0..CODEWORD_SYMBOLS {
            for position_2 in position_1 + 1..CODEWORD_SYMBOLS {
                for position_3 in position_2 + 1..CODEWORD_SYMBOLS {
                    let mut received = expected;

                    received[position_1] ^= 0x1;
                    received[position_2] ^= 0x2;
                    received[position_3] ^= 0x4;

                    match ReedSolomonCode::decode(&mut received) {
                        Ok(_) => assert_ne!(received, expected),
                        Err(error) => {
                            assert_eq!(error, FrameHeaderErrorControlError::UncorrectableErrors);
                            uncorrectable += 1;
                        },
                    }
                }
            }
        }

        assert!(uncorrectable > 0);
    }
}
