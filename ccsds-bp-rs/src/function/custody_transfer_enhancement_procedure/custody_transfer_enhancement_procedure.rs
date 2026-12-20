use crate::function::BundleWriter;
use crate::function::INTERPLANETARY_NETWORK_SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH;
use crate::function::ProcedureError;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::decode_slot;
use crate::function::encode_node_scheme_specific_part;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::node_endpoint_identifier;
use crate::function::replace_stored_bundle;
use crate::function::split_working_buffer;
use crate::protocol_data_unit::block_processing_control_flags::block_processing_control_flags::BlockProcessingControlFlags;
use crate::protocol_data_unit::canonical_bundle_block::canonical_bundle_block::CanonicalBundleBlock;
use crate::protocol_data_unit::custody_transfer_enhancement_block::BLOCK_TYPE_CODE_CUSTODY_TRANSFER_ENHANCEMENT_BLOCK;
use crate::protocol_data_unit::custody_transfer_enhancement_block::custody_transfer_enhancement_block::CustodyTransferEnhancementBlock;

/// CCSDS 734.2-B-1 - D3.3 Custody Transfer Enhancement Block
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CustodyTransferEnhancementProcedure;

impl CustodyTransferEnhancementProcedure {
    /// CCSDS 734.2-B-1 - D3.3 Custody Transfer Enhancement Block
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 734.2-B-1 - D4.2.2 Requirements
    pub fn enhance<Mib: ManagementInformationBase, Neighbor: Copy>(&self, management_information_base: &Mib, state: &mut BundleProtocolAgentState<'_, Neighbor>, index: usize) -> Result<usize, ProcedureError> {
        if let Err(error) = state.bundle_state(index) {
            return Err(error);
        }

        let custody_identifier = state.next_custody_identifier();
        let mut node_scheme_specific_part = [0u8; INTERPLANETARY_NETWORK_SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH];

        let node_scheme_specific_part_length = match encode_node_scheme_specific_part(management_information_base, &mut node_scheme_specific_part) {
            Ok(node_scheme_specific_part_length) => node_scheme_specific_part_length,
            Err(error) => return Err(error),
        };

        let custody_transfer_enhancement_block = CustodyTransferEnhancementBlock::new(custody_identifier, node_endpoint_identifier(&node_scheme_specific_part[..node_scheme_specific_part_length]));
        let mut custody_transfer_enhancement_block_buffer = [0u8; 64];

        let custody_transfer_enhancement_block_length = match custody_transfer_enhancement_block.encode(&mut custody_transfer_enhancement_block_buffer) {
            Ok(custody_transfer_enhancement_block_length) => custody_transfer_enhancement_block_length,
            Err(_) => return Err(ProcedureError::WorkingBufferTooSmall),
        };

        let mut block_processing_control_flags = BlockProcessingControlFlags::default();

        block_processing_control_flags.set_block_must_be_replicated_in_every_fragment(true);
        block_processing_control_flags.set_discard_block_if_it_cannot_be_processed(true);

        let new_block = CanonicalBundleBlock::new(BLOCK_TYPE_CODE_CUSTODY_TRANSFER_ENHANCEMENT_BLOCK, block_processing_control_flags, None, &custody_transfer_enhancement_block_buffer[..custody_transfer_enhancement_block_length]);

        let bundle_length = {
            let bundle = match decode_slot(state.stored_bundles, index) {
                Ok(bundle) => bundle,
                Err(error) => return Err(error),
            };

            let is_kept = |canonical_bundle_block: &CanonicalBundleBlock<'_>| canonical_bundle_block.block_type_code != BLOCK_TYPE_CODE_CUSTODY_TRANSFER_ENHANCEMENT_BLOCK;
            let block_count = bundle.canonical_bundle_blocks.iter().filter(|canonical_bundle_block| is_kept(canonical_bundle_block)).count() + 1;

            let (_, _, bundle_buffer) = match split_working_buffer(state.working_buffer) {
                Ok(buffers) => buffers,
                Err(error) => return Err(error),
            };

            let mut bundle_writer = BundleWriter::new(bundle_buffer);

            if let Err(error) = bundle_writer.primary_bundle_block(&bundle.primary_bundle_block) {
                return Err(error);
            }

            let mut written_block_count = 0;

            for canonical_bundle_block in bundle.canonical_bundle_blocks.iter().filter(|canonical_bundle_block| is_kept(canonical_bundle_block)) {
                if canonical_bundle_block.is_bundle_payload_block() {
                    written_block_count += 1;

                    if let Err(error) = bundle_writer.canonical_bundle_block(&new_block, written_block_count == block_count) {
                        return Err(error);
                    }
                }

                written_block_count += 1;

                if let Err(error) = bundle_writer.canonical_bundle_block(&canonical_bundle_block, written_block_count == block_count) {
                    return Err(error);
                }
            }

            bundle_writer.length
        };

        let index = match replace_stored_bundle(state, index, bundle_length) {
            Ok(index) => index,
            Err(error) => return Err(error),
        };

        match state.bundle_state_mut(index) {
            Ok(bundle_state) => bundle_state.custody_identifier = Some(custody_identifier),
            Err(error) => return Err(error),
        }

        Ok(index)
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::custody_transfer_enhancement_procedure::custody_transfer_enhancement_procedure::CustodyTransferEnhancementProcedure;
    use crate::function::decode_stored_bundle;
    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::agent_state;
    use crate::function::test::endpoint_identifier;
    use crate::function::valid_custody_transfer_enhancement_block;
    use crate::protocol_data_unit::custody_transfer_enhancement_block::BLOCK_TYPE_CODE_CUSTODY_TRANSFER_ENHANCEMENT_BLOCK;
    use crate::protocol_data_unit::custody_transfer_enhancement_block::custody_transfer_enhancement_block::CustodyTransferEnhancementBlock;

    #[test]
    fn adds_a_custody_transfer_enhancement_block_naming_the_node() {
        agent_state!(state, 1);
        let mut test_bundle = TestBundle::new(SINGLETON, b"data");

        test_bundle.custodian = b"ipn:2.0";

        let index = test_bundle.store(&mut state, BundleState::new(None, 0)).unwrap();

        state.next_custody_identifier = 7;

        let index = CustodyTransferEnhancementProcedure::new().enhance(&TestManagementInformationBase::new(2), &mut state, index).unwrap();

        assert_eq!(state.bundle_state(index).unwrap().custody_identifier, Some(7));

        let bundle = decode_stored_bundle(&state, index).unwrap();
        let mut blocks = bundle.canonical_bundle_blocks.iter();
        let block = blocks.next().unwrap();

        assert_eq!(block.block_type_code, BLOCK_TYPE_CODE_CUSTODY_TRANSFER_ENHANCEMENT_BLOCK);
        assert!(block.block_processing_control_flags.block_must_be_replicated_in_every_fragment());
        assert!(block.block_processing_control_flags.discard_block_if_it_cannot_be_processed());
        assert_eq!(CustodyTransferEnhancementBlock::decode(block.block_type_specific_data).unwrap(), CustodyTransferEnhancementBlock::new(7, endpoint_identifier(b"ipn:2.0")));
        assert!(blocks.next().unwrap().is_bundle_payload_block());
        assert!(blocks.next().is_none());
        assert_eq!(valid_custody_transfer_enhancement_block(&bundle), Some(7));
    }

    #[test]
    fn replaces_an_existing_custody_transfer_enhancement_block() {
        agent_state!(state, 1);
        let mut test_bundle = TestBundle::new(SINGLETON, b"data");

        test_bundle.custodian = b"ipn:2.0";

        let index = test_bundle.store(&mut state, BundleState::new(None, 0)).unwrap();
        let management_information_base = TestManagementInformationBase::new(2);
        let index = CustodyTransferEnhancementProcedure::new().enhance(&management_information_base, &mut state, index).unwrap();
        let index = CustodyTransferEnhancementProcedure::new().enhance(&management_information_base, &mut state, index).unwrap();

        let bundle = decode_stored_bundle(&state, index).unwrap();

        assert_eq!(bundle.canonical_bundle_blocks.iter().filter(|block| block.block_type_code == BLOCK_TYPE_CODE_CUSTODY_TRANSFER_ENHANCEMENT_BLOCK).count(), 1);
        assert_eq!(valid_custody_transfer_enhancement_block(&bundle), Some(1));
    }

    #[test]
    fn rejects_an_unknown_bundle() {
        agent_state!(state, 1);

        assert_eq!(CustodyTransferEnhancementProcedure::new().enhance(&TestManagementInformationBase::new(2), &mut state, 0), Err(ProcedureError::UnknownBundle));
    }
}
