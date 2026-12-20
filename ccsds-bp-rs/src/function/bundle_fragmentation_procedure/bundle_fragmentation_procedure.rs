use crate::function::BundleWriter;
use crate::function::ProcedureError;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::decode_slot;
use crate::function::split_working_buffer;
use crate::function::store_bundle;
use crate::protocol_data_unit::bundle::bundle::Bundle;
use crate::protocol_data_unit::canonical_bundle_block::canonical_bundle_block::CanonicalBundleBlock;

/// RFC 5050 - 5.8 Bundle Fragmentation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BundleFragmentationProcedure;

impl BundleFragmentationProcedure {
    /// RFC 5050 - 5.8 Bundle Fragmentation
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 5.8 Bundle Fragmentation
    pub fn fragment<Neighbor: Copy>(&self, state: &mut BundleProtocolAgentState<'_, Neighbor>, index: usize, maximum_bundle_length: usize) -> Result<(usize, usize), ProcedureError> {
        let bundle_state = match state.bundle_state(index) {
            Ok(bundle_state) => *bundle_state,
            Err(error) => return Err(error),
        };

        let (first_payload_length, first_fragment_length) = {
            let bundle = match decode_slot(state.stored_bundles, index) {
                Ok(bundle) => bundle,
                Err(error) => return Err(error),
            };

            let payload_length = match bundle.bundle_payload_block() {
                Some(bundle_payload_block) => bundle_payload_block.block_type_specific_data.len(),
                None => 0,
            };

            if bundle.primary_bundle_block.bundle_processing_control_flags.bundle_must_not_be_fragmented() || payload_length < 2 {
                return Err(ProcedureError::BundleCannotBeFragmented);
            }

            let (_, _, bundle_buffer) = match split_working_buffer(state.working_buffer) {
                Ok(buffers) => buffers,
                Err(error) => return Err(error),
            };

            let mut first_payload_length = payload_length - 1;

            loop {
                let fragment_length = match write_fragment(&bundle, bundle_buffer, 0, first_payload_length) {
                    Ok(fragment_length) => fragment_length,
                    Err(ProcedureError::WorkingBufferTooSmall) => usize::MAX,
                    Err(error) => return Err(error),
                };

                if fragment_length <= maximum_bundle_length {
                    break (first_payload_length, fragment_length);
                }

                if first_payload_length == 1 {
                    return Err(ProcedureError::BundleCannotBeFragmented);
                }

                let excess = fragment_length.saturating_sub(maximum_bundle_length).min(first_payload_length - 1);

                first_payload_length = (first_payload_length - excess).max(1);
            }
        };

        let first_index = match store_bundle(state, first_fragment_length, bundle_state) {
            Ok(first_index) => first_index,
            Err(error) => return Err(error),
        };

        let second_fragment_length = {
            let bundle = match decode_slot(state.stored_bundles, index) {
                Ok(bundle) => bundle,
                Err(error) => return Err(error),
            };

            let payload_length = match bundle.bundle_payload_block() {
                Some(bundle_payload_block) => bundle_payload_block.block_type_specific_data.len(),
                None => 0,
            };

            let (_, _, bundle_buffer) = match split_working_buffer(state.working_buffer) {
                Ok(buffers) => buffers,
                Err(error) => return Err(error),
            };

            match write_fragment(&bundle, bundle_buffer, first_payload_length, payload_length) {
                Ok(second_fragment_length) => second_fragment_length,
                Err(error) => {
                    state.stored_bundles[first_index].state = None;

                    return Err(error);
                },
            }
        };

        state.stored_bundles[index].state = None;

        let second_index = match store_bundle(state, second_fragment_length, bundle_state) {
            Ok(second_index) => second_index,
            Err(error) => {
                state.stored_bundles[first_index].state = None;
                state.stored_bundles[index].state = Some(bundle_state);

                return Err(error);
            },
        };

        state.managed_information.fragmentation += 1;
        state.managed_information.number_of_fragments += 2;

        Ok((first_index, second_index))
    }
}

fn write_fragment(bundle: &Bundle<'_>, buffer: &mut [u8], payload_start: usize, payload_end: usize) -> Result<usize, ProcedureError> {
    let first = payload_start == 0;
    let is_included = |canonical_bundle_block: &CanonicalBundleBlock<'_>, after_payload: bool| {
        canonical_bundle_block.is_bundle_payload_block() || canonical_bundle_block.block_processing_control_flags.block_must_be_replicated_in_every_fragment() || (first != after_payload)
    };

    let mut included_block_count = 0;
    let mut after_payload = false;

    for canonical_bundle_block in bundle.canonical_bundle_blocks.iter() {
        if is_included(&canonical_bundle_block, after_payload) {
            included_block_count += 1;
        }

        if canonical_bundle_block.is_bundle_payload_block() {
            after_payload = true;
        }
    }

    let primary_bundle_block = bundle.primary_bundle_block;
    let mut fragment_primary_bundle_block = primary_bundle_block;
    let fragment_offset = primary_bundle_block.fragment_offset.unwrap_or(0);

    let total_application_data_unit_length = match primary_bundle_block.total_application_data_unit_length {
        Some(total_application_data_unit_length) => total_application_data_unit_length,
        None => match bundle.bundle_payload_block() {
            Some(bundle_payload_block) => bundle_payload_block.block_type_specific_data.len() as u64,
            None => 0,
        },
    };

    fragment_primary_bundle_block.bundle_processing_control_flags.set_bundle_is_a_fragment(true);
    fragment_primary_bundle_block.fragment_offset = Some(fragment_offset + payload_start as u64);
    fragment_primary_bundle_block.total_application_data_unit_length = Some(total_application_data_unit_length);

    let mut bundle_writer = BundleWriter::new(buffer);

    if let Err(error) = bundle_writer.primary_bundle_block(&fragment_primary_bundle_block) {
        return Err(error);
    }

    let mut written_block_count = 0;
    let mut after_payload = false;

    for canonical_bundle_block in bundle.canonical_bundle_blocks.iter() {
        if is_included(&canonical_bundle_block, after_payload) {
            let mut written_block = canonical_bundle_block;

            if canonical_bundle_block.is_bundle_payload_block() {
                written_block.block_type_specific_data = &canonical_bundle_block.block_type_specific_data[payload_start..payload_end];
            }

            written_block_count += 1;

            if let Err(error) = bundle_writer.canonical_bundle_block(&written_block, written_block_count == included_block_count) {
                return Err(error);
            }
        }

        if canonical_bundle_block.is_bundle_payload_block() {
            after_payload = true;
        }
    }

    Ok(bundle_writer.length)
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::bundle_fragmentation_procedure::bundle_fragmentation_procedure::BundleFragmentationProcedure;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::decode_stored_bundle;
    use crate::function::test::MUST_NOT_BE_FRAGMENTED;
    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::function::test::agent_state;
    use crate::function::test::stored_bundle_count;

    #[test]
    fn replaces_a_bundle_with_two_fragments() {
        agent_state!(state, 2);
        let index = TestBundle::new(SINGLETON, b"0123456789").store(&mut state, BundleState::new(Some(4), 0)).unwrap();
        let bundle_length = state.stored_bundles[index].length;

        let (first, second) = BundleFragmentationProcedure::new().fragment(&mut state, index, bundle_length).unwrap();

        assert!(state.stored_bundles[first].length <= bundle_length);
        assert_eq!(stored_bundle_count(&state), 2);
        assert_eq!(state.bundle_state(first).unwrap().local_bundle_identifier, Some(4));

        let first_fragment = decode_stored_bundle(&state, first).unwrap();
        let second_fragment = decode_stored_bundle(&state, second).unwrap();
        let first_payload = first_fragment.bundle_payload_block().unwrap().block_type_specific_data;
        let second_payload = second_fragment.bundle_payload_block().unwrap().block_type_specific_data;

        assert!(first_fragment.primary_bundle_block.bundle_processing_control_flags.bundle_is_a_fragment());
        assert_eq!(first_fragment.primary_bundle_block.fragment_offset, Some(0));
        assert_eq!(second_fragment.primary_bundle_block.fragment_offset, Some(first_payload.len() as u64));
        assert_eq!(second_fragment.primary_bundle_block.total_application_data_unit_length, Some(10));
        assert_eq!(first_payload.len() + second_payload.len(), 10);
        assert_eq!(&b"0123456789"[..first_payload.len()], first_payload);
        assert_eq!(&b"0123456789"[first_payload.len()..], second_payload);
        assert_eq!(state.managed_information.fragmentation, 1);
        assert_eq!(state.managed_information.number_of_fragments, 2);
    }

    #[test]
    fn fits_the_first_fragment_within_the_maximum_length() {
        agent_state!(state, 2);
        let index = TestBundle::new(SINGLETON, b"0123456789").store(&mut state, BundleState::new(None, 0)).unwrap();
        let maximum_bundle_length = state.stored_bundles[index].length - 6;

        let (first, _) = BundleFragmentationProcedure::new().fragment(&mut state, index, maximum_bundle_length).unwrap();

        assert!(state.stored_bundles[first].length <= maximum_bundle_length);
    }

    #[test]
    fn rejects_a_bundle_that_must_not_be_fragmented() {
        agent_state!(state, 2);
        let index = TestBundle::new(SINGLETON | MUST_NOT_BE_FRAGMENTED, b"0123456789").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert_eq!(BundleFragmentationProcedure::new().fragment(&mut state, index, 10), Err(ProcedureError::BundleCannotBeFragmented));
    }

    #[test]
    fn rejects_a_maximum_length_below_the_fragment_overhead() {
        agent_state!(state, 2);
        let index = TestBundle::new(SINGLETON, b"0123456789").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert_eq!(BundleFragmentationProcedure::new().fragment(&mut state, index, 10), Err(ProcedureError::BundleCannotBeFragmented));
        assert_eq!(stored_bundle_count(&state), 1);
    }

    #[test]
    fn rejects_fragmentation_without_storage() {
        agent_state!(state, 1);
        let index = TestBundle::new(SINGLETON, b"0123456789").store(&mut state, BundleState::new(None, 0)).unwrap();
        let bundle_length = state.stored_bundles[index].length;

        assert_eq!(BundleFragmentationProcedure::new().fragment(&mut state, index, bundle_length), Err(ProcedureError::BundlePoolFull));
        assert_eq!(stored_bundle_count(&state), 1);
    }
}
