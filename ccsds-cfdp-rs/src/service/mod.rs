pub mod cfdp_service;
pub mod entity;
pub mod unitdata_transfer_service;
#[cfg(all(test, feature = "async"))]
pub(crate) mod async_test_support;
#[cfg(test)]
pub(crate) mod test_support;

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::finished::FileStatus;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::service::cfdp_service::cancel_request::CancelRequest;
    use crate::service::cfdp_service::put_request::PutRequest;
    use crate::service::test_support::DELIVERED;
    use crate::service::test_support::Event;
    use crate::service::test_support::assert_delivered;
    use crate::service::test_support::canceled;
    use crate::service::test_support::exchange;
    use crate::service::test_support::file_request;
    use crate::service::test_support::put;
    use crate::service::test_support::request;
    use crate::service::test_support::test_node;

    #[test]
    fn transfers_a_file_end_to_end() {
        for transmission_mode in [TransmissionMode::Acknowledged, TransmissionMode::Unacknowledged] {
            test_node!(sender, 1);
            test_node!(receiver, 2);

            put(&mut sender, file_request(transmission_mode));
            exchange(&mut sender, &mut receiver, |_| false);

            assert_delivered(&sender, &receiver);
            assert!(sender.is_idle());
            assert!(receiver.is_idle());
        }
    }

    #[test]
    fn transfers_metadata_end_to_end() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        put(&mut sender, PutRequest::new(2, None, None, None, &[], None, Some(TransmissionMode::Acknowledged), None, &[&[1, 2], &[3]], &[]).unwrap());
        exchange(&mut sender, &mut receiver, |_| false);

        assert!(receiver.contains(Event::MetadataReceived { file_size: None, messages_to_user: 2 }));
        assert!(matches!(receiver.finished(), Some(Event::TransactionFinished { condition_code: ConditionCode::NoError, file_status: FileStatus::Unreported, .. })));
        assert_ne!(receiver.finished(), Some(DELIVERED));
        assert!(sender.is_idle());
        assert!(receiver.is_idle());
    }

    #[test]
    fn cancels_a_transfer_end_to_end() {
        test_node!(sender, 1);
        test_node!(receiver, 2);

        let transaction_identifier = put(&mut sender, file_request(TransmissionMode::Acknowledged));

        sender.protocol_data_unit_count = 2;

        assert_eq!(request!(sender.cancel_request(CancelRequest::new(transaction_identifier))), Ok(()));

        exchange(&mut sender, &mut receiver, |_| false);

        assert_eq!(receiver.finished(), Some(canceled(ConditionCode::CancelRequestReceived, FileStatus::DiscardedDeliberately)));
        assert!(sender.is_idle());
        assert!(receiver.is_idle());
    }
}

#[cfg(all(test, feature = "async"))]
mod async_test {
    use core::cell::Cell;
    use core::pin::pin;

    use ccsds_io_rs::select::Selected2;
    use ccsds_io_rs::select::select2;
    use ccsds_io_rs::test_support::block_on;

    use crate::function::ProcedureError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::CfdpProtocolDataUnitError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::service::async_test_support::Exhausted;
    use crate::service::async_test_support::Link;
    use crate::service::async_test_support::TestInputs;
    use crate::service::async_test_support::async_entity;
    use crate::service::entity::AsyncEntityError;
    use crate::service::entity::EntityError;
    use crate::service::entity::EntityInput;
    use crate::service::test_support::file_request;

    #[test]
    fn transfers_a_file_end_to_end() {
        for transmission_mode in [TransmissionMode::Acknowledged, TransmissionMode::Unacknowledged] {
            let (forward, backward, finished) = (Link::new(), Link::new(), Cell::new(0));

            async_entity!(sender, 1, &forward, &backward, &finished);
            async_entity!(receiver, 2, &backward, &forward, &finished);

            let entity_inputs = [EntityInput::PutRequest(file_request(transmission_mode))];
            let mut sending_inputs = TestInputs { entity_inputs: &entity_inputs, index: 0, finished: &finished, finished_at: 2 };
            let mut receiving_inputs = TestInputs { entity_inputs: &[], index: 0, finished: &finished, finished_at: 2 };
            let mut buffers = [[0u8; 128]; 6];
            let [buffer_1, buffer_2, buffer_3, buffer_4, buffer_5, buffer_6] = &mut buffers;

            let async_entity_error = block_on(async {
                let sending = pin!(sender.run(&mut sending_inputs, buffer_1, buffer_2, buffer_3));
                let receiving = pin!(receiver.run(&mut receiving_inputs, buffer_4, buffer_5, buffer_6));

                match select2(sending, receiving).await {
                    Selected2::First(async_entity_error) | Selected2::Second(async_entity_error) => async_entity_error,
                }
            });

            assert_eq!(async_entity_error, AsyncEntityError::InputError(Exhausted));
            assert_eq!(receiver.virtual_filestore().received_file, sender.virtual_filestore().source_file);
            assert_eq!(sender.user().condition_code, Some(ConditionCode::NoError));
            assert_eq!(receiver.user().condition_code, Some(ConditionCode::NoError));
        }
    }

    #[test]
    fn transfers_a_file_after_rejected_protocol_data_units() {
        let (forward, backward, finished) = (Link::new(), Link::new(), Cell::new(0));

        async_entity!(sender, 1, &forward, &backward, &finished);
        async_entity!(receiver, 2, &backward, &forward, &finished);

        // An incomplete header, then a File Data PDU from entity 9, which has no configuration information.
        for protocol_data_unit in [&[0][..], &[0x30, 0, 5, 1, 9, 0, 1, 2, 0, 0, 0, 0, 0xAA]] {
            forward.push(protocol_data_unit);
        }

        backward.push(&[0]);

        let entity_inputs = [EntityInput::PutRequest(file_request(TransmissionMode::Acknowledged))];
        let mut sending_inputs = TestInputs { entity_inputs: &entity_inputs, index: 0, finished: &finished, finished_at: 2 };
        let mut receiving_inputs = TestInputs { entity_inputs: &[], index: 0, finished: &finished, finished_at: 2 };
        let mut buffers = [[0u8; 128]; 6];
        let [buffer_1, buffer_2, buffer_3, buffer_4, buffer_5, buffer_6] = &mut buffers;

        let async_entity_error = block_on(async {
            let sending = pin!(sender.run(&mut sending_inputs, buffer_1, buffer_2, buffer_3));
            let receiving = pin!(receiver.run(&mut receiving_inputs, buffer_4, buffer_5, buffer_6));

            match select2(sending, receiving).await {
                Selected2::First(async_entity_error) | Selected2::Second(async_entity_error) => async_entity_error,
            }
        });

        assert_eq!(async_entity_error, AsyncEntityError::InputError(Exhausted));
        assert_eq!(sender.user().entity_errors, 1);
        assert_eq!(sender.user().entity_error, Some(EntityError::CfdpProtocolDataUnitError(CfdpProtocolDataUnitError::InvalidLength)));
        assert_eq!(receiver.user().entity_errors, 2);
        assert_eq!(receiver.user().entity_error, Some(EntityError::ProcedureError(ProcedureError::UnknownRemoteEntity)));
        assert_eq!(receiver.virtual_filestore().received_file, sender.virtual_filestore().source_file);
        assert_eq!(receiver.user().condition_code, Some(ConditionCode::NoError));
    }
}
