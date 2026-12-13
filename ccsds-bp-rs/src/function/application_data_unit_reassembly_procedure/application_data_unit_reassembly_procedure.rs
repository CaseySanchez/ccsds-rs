use crate::function::BundleWriter;
use crate::function::ProcedureError;
use crate::function::bundle_protocol_agent_state::StoredBundle;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::decode_slot;
use crate::function::replace_stored_bundle;
use crate::function::split_working_buffer;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;

/// RFC 5050 - 5.9 Application Data Unit Reassembly
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ApplicationDataUnitReassemblyProcedure;

impl ApplicationDataUnitReassemblyProcedure {
    /// RFC 5050 - 5.9 Application Data Unit Reassembly
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 5.9 Application Data Unit Reassembly
    pub fn reassemble<Neighbor: Copy>(&self, state: &mut BundleProtocolAgentState<'_, Neighbor>, index: usize) -> Result<Option<usize>, ProcedureError> {
        let reassembled_length = {
            let fragment = match decode_slot(state.stored_bundles, index) {
                Ok(fragment) => fragment,
                Err(error) => return Err(error),
            };

            let source = match fragment.primary_bundle_block.source_endpoint_identifier() {
                Ok(source) => source,
                Err(error) => return Err(ProcedureError::PrimaryBundleBlockError(error)),
            };

            let creation_timestamp = fragment.primary_bundle_block.creation_timestamp;
            let total_application_data_unit_length = fragment.primary_bundle_block.total_application_data_unit_length.unwrap_or(0);
            let mut covered = 0;

            while let Some(end) = (0..state.stored_bundles.len())
                .filter_map(|other_index| fragment_extent(state.stored_bundles, other_index, &source, creation_timestamp))
                .filter(|(fragment_offset, fragment_length)| *fragment_offset <= covered && fragment_offset + fragment_length > covered)
                .map(|(fragment_offset, fragment_length)| fragment_offset + fragment_length)
                .max()
            {
                covered = end;
            }

            if covered < total_application_data_unit_length {
                None
            } else {
                let (_, record_buffer, bundle_buffer) = match split_working_buffer(state.working_buffer) {
                    Ok(buffers) => buffers,
                    Err(error) => return Err(error),
                };

                let application_data_unit_length = match usize::try_from(total_application_data_unit_length) {
                    Ok(application_data_unit_length) if application_data_unit_length <= record_buffer.len() => application_data_unit_length,
                    _ => return Err(ProcedureError::WorkingBufferTooSmall),
                };

                for other_index in 0..state.stored_bundles.len() {
                    if let Some((fragment_offset, fragment_length)) = fragment_extent(state.stored_bundles, other_index, &source, creation_timestamp)
                        && let Ok(other) = decode_slot(state.stored_bundles, other_index)
                        && let Some(bundle_payload_block) = other.bundle_payload_block()
                    {
                        let fragment_start = fragment_offset as usize;
                        let fragment_end = ((fragment_offset + fragment_length) as usize).min(application_data_unit_length);
                        let payload_end = fragment_end - fragment_start;

                        record_buffer[fragment_start..fragment_end].copy_from_slice(&bundle_payload_block.block_type_specific_data[..payload_end]);
                    }
                }

                let mut primary_bundle_block = fragment.primary_bundle_block;

                primary_bundle_block.bundle_processing_control_flags.set_bundle_is_a_fragment(false);
                primary_bundle_block.fragment_offset = None;
                primary_bundle_block.total_application_data_unit_length = None;

                let mut bundle_writer = BundleWriter::new(bundle_buffer);

                if let Err(error) = bundle_writer.primary_bundle_block(&primary_bundle_block) {
                    return Err(error);
                }

                for canonical_bundle_block in fragment.canonical_bundle_blocks.iter() {
                    let mut written_block = canonical_bundle_block;

                    if canonical_bundle_block.is_bundle_payload_block() {
                        written_block.block_type_specific_data = &record_buffer[..application_data_unit_length];
                    }

                    if let Err(error) = bundle_writer.canonical_bundle_block(&written_block, canonical_bundle_block.block_processing_control_flags.last_block()) {
                        return Err(error);
                    }
                }

                Some(bundle_writer.length)
            }
        };

        match reassembled_length {
            Some(reassembled_length) => {
                for other_index in 0..state.stored_bundles.len() {
                    let is_fragment = other_index != index && {
                        match decode_slot(state.stored_bundles, index) {
                            Ok(fragment) => match fragment.primary_bundle_block.source_endpoint_identifier() {
                                Ok(source) => fragment_extent(state.stored_bundles, other_index, &source, fragment.primary_bundle_block.creation_timestamp).is_some(),
                                Err(_) => false,
                            },
                            Err(_) => false,
                        }
                    };

                    if is_fragment && let Some(other_state) = &mut state.stored_bundles[other_index].state {
                        other_state.retention_constraints.reassembly_pending = false;
                        state.discard_if_unconstrained(other_index);
                    }
                }

                match state.bundle_state_mut(index) {
                    Ok(bundle_state) => bundle_state.retention_constraints.reassembly_pending = false,
                    Err(error) => return Err(error),
                }

                match replace_stored_bundle(state, index, reassembled_length) {
                    Ok(index) => Ok(Some(index)),
                    Err(error) => Err(error),
                }
            },
            None => {
                match state.bundle_state_mut(index) {
                    Ok(bundle_state) => bundle_state.retention_constraints.reassembly_pending = true,
                    Err(error) => return Err(error),
                }

                Ok(None)
            },
        }
    }
}

fn fragment_extent<Neighbor>(stored_bundles: &[StoredBundle<'_, Neighbor>], index: usize, source: &EndpointIdentifier<'_>, creation_timestamp: CreationTimestamp) -> Option<(u64, u64)> {
    match decode_slot(stored_bundles, index) {
        Ok(bundle) => {
            let primary_bundle_block = bundle.primary_bundle_block;

            if !primary_bundle_block.bundle_processing_control_flags.bundle_is_a_fragment()
                || primary_bundle_block.creation_timestamp != creation_timestamp
                || primary_bundle_block.source_endpoint_identifier().ok().as_ref() != Some(source)
            {
                return None;
            }

            match (primary_bundle_block.fragment_offset, bundle.bundle_payload_block()) {
                (Some(fragment_offset), Some(bundle_payload_block)) => Some((fragment_offset, bundle_payload_block.block_type_specific_data.len() as u64)),
                _ => None,
            }
        },
        Err(_) => None,
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::application_data_unit_reassembly_procedure::application_data_unit_reassembly_procedure::ApplicationDataUnitReassemblyProcedure;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::decode_stored_bundle;
    use crate::function::test::BUNDLE_IS_A_FRAGMENT;
    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::function::test::agent_state;
    use crate::function::test::stored_bundle_count;

    fn fragment(fragment_offset: u64, payload: &'static [u8]) -> TestBundle {
        let mut test_bundle = TestBundle::new(SINGLETON | BUNDLE_IS_A_FRAGMENT, payload);

        test_bundle.fragment = Some((fragment_offset, 10));

        test_bundle
    }

    #[test]
    fn waits_for_missing_fragments() {
        agent_state!(state, 2);
        let index = fragment(0, b"0123").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert_eq!(ApplicationDataUnitReassemblyProcedure::new().reassemble(&mut state, index), Ok(None));
        assert!(state.bundle_state(index).unwrap().retention_constraints.reassembly_pending);
    }

    #[test]
    fn reassembles_overlapping_fragments() {
        agent_state!(state, 3);
        let first = fragment(0, b"0123").store(&mut state, BundleState::new(None, 0)).unwrap();

        ApplicationDataUnitReassemblyProcedure::new().reassemble(&mut state, first).unwrap();

        let second = fragment(6, b"6789").store(&mut state, BundleState::new(None, 1)).unwrap();

        ApplicationDataUnitReassemblyProcedure::new().reassemble(&mut state, second).unwrap();

        let third = fragment(3, b"3456").store(&mut state, BundleState::new(None, 2)).unwrap();
        let reassembled = ApplicationDataUnitReassemblyProcedure::new().reassemble(&mut state, third).unwrap().unwrap();

        assert_eq!(stored_bundle_count(&state), 1);

        let bundle = decode_stored_bundle(&state, reassembled).unwrap();

        assert!(!bundle.primary_bundle_block.bundle_processing_control_flags.bundle_is_a_fragment());
        assert_eq!(bundle.primary_bundle_block.fragment_offset, None);
        assert_eq!(bundle.bundle_payload_block().unwrap().block_type_specific_data, b"0123456789");
    }

    #[test]
    fn rejects_an_unknown_bundle() {
        agent_state!(state, 1);

        assert_eq!(ApplicationDataUnitReassemblyProcedure::new().reassemble(&mut state, 0), Err(ProcedureError::UnknownBundle));
    }
}
