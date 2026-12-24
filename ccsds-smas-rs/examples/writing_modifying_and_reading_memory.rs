//! Implements the Memory Access Service traits with a subnetwork that holds the memory at the destination and serves WRITE.request, READ/MODIFY/WRITE.request, and READ.request.

use ccsds_smas_rs::service::memory_access_service::MemoryAccessServiceParameters;
use ccsds_smas_rs::service::memory_access_service::ReadModifyWriteError;
use ccsds_smas_rs::service::memory_access_service::memory_access_service_provider::MemoryAccessServiceProvider;
use ccsds_smas_rs::service::memory_access_service::memory_access_service_user::MemoryAccessServiceUser;
use ccsds_smas_rs::service::memory_access_service::primitive::memory_access_result_indication::MemoryAccessResultIndication;
use ccsds_smas_rs::service::memory_access_service::primitive::read_indication::ReadIndication;
use ccsds_smas_rs::service::memory_access_service::primitive::read_modify_write_request::ReadModifyWriteRequest;
use ccsds_smas_rs::service::memory_access_service::primitive::read_request::ReadRequest;
use ccsds_smas_rs::service::memory_access_service::primitive::write_request::WriteRequest;

const MEMORY_LENGTH: usize = 8;
const MEMORY_ACCESS_SERVICE_ACCESS_POINT_ADDRESS: u8 = 0x01;
const DESTINATION_ADDRESS: u8 = 0x10;
const MEMORY_IDENTIFIER: u8 = 0;
const START_MEMORY_ADDRESS: usize = 2;
const SIZE: usize = 2;
const SUCCESS: u8 = 0;

// The caller defines the type of each service parameter that the document leaves to the implementation.
struct Parameters;

impl MemoryAccessServiceParameters for Parameters {
    type MemoryAccessServiceAccessPointAddress = u8;
    type DestinationAddress = u8;
    type TransactionIdentifier = u16;
    type MemoryIdentifier = u8;
    type MemoryAddress = usize;
    type Size = usize;
    type Channel = u8;
    type Priority = u8;
    type Authorization = u32;
    type ResultMetadata = u8;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UserError {
    MissingData,
    UnexpectedDataLength,
}

struct User {
    data: [u8; SIZE],
    memory_access_result_indications: usize,
}

impl MemoryAccessServiceUser<Parameters> for User {
    type Error = UserError;

    // READ.indication
    fn read_indication<Data: AsRef<[u8]>>(&mut self, read_indication: ReadIndication<Parameters, Data>) -> Result<(), Self::Error> {
        let data = match read_indication.data {
            Some(data) => data,
            None => return Err(UserError::MissingData),
        };

        println!("writing_modifying_and_reading_memory: READ.indication transaction {}, Start Memory Address {}, Size {}, Data {:02X?}", read_indication.transaction_identifier, read_indication.start_memory_address, read_indication.size, data.as_ref());

        if data.as_ref().len() != self.data.len() {
            return Err(UserError::UnexpectedDataLength);
        }

        self.data.copy_from_slice(data.as_ref());

        Ok(())
    }

    // MEMORY_ACCESS_RESULT.indication
    fn memory_access_result_indication(&mut self, memory_access_result_indication: MemoryAccessResultIndication<Parameters>) -> Result<(), Self::Error> {
        println!("writing_modifying_and_reading_memory: MEMORY_ACCESS_RESULT.indication transaction {}, Start Memory Address {}, Size {}, Result Metadata {}", memory_access_result_indication.transaction_identifier, memory_access_result_indication.start_memory_address, memory_access_result_indication.size, memory_access_result_indication.result_metadata);

        self.memory_access_result_indications += 1;

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SubnetworkError {
    MemoryAddressOutOfRange,
    DataLengthMismatch,
    ReadModifyWriteError(ReadModifyWriteError),
    UserError(UserError),
}

// The protocol providing the service. This one holds the memory at the destination.
struct Subnetwork<'u> {
    memory: [u8; MEMORY_LENGTH],
    user: &'u mut User,
}

// The octets of the memory from the Start Memory Address for the Size.
fn data_memory(memory: &mut [u8], start_memory_address: usize, size: usize) -> Result<&mut [u8], SubnetworkError> {
    let data_memory_start = start_memory_address;

    let data_memory_end = match data_memory_start.checked_add(size) {
        Some(data_memory_end) => data_memory_end,
        None => return Err(SubnetworkError::MemoryAddressOutOfRange),
    };

    match memory.get_mut(data_memory_start..data_memory_end) {
        Some(data_memory) => Ok(data_memory),
        None => Err(SubnetworkError::MemoryAddressOutOfRange),
    }
}

impl Subnetwork<'_> {
    // MEMORY_ACCESS_RESULT.indication when the request asks for an acknowledgment.
    fn acknowledge(&mut self, acknowledge: Option<bool>, memory_access_result_indication: MemoryAccessResultIndication<Parameters>) -> Result<(), SubnetworkError> {
        if acknowledge != Some(true) {
            return Ok(());
        }

        match self.user.memory_access_result_indication(memory_access_result_indication) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(SubnetworkError::UserError(user_error)),
        }
    }
}

impl MemoryAccessServiceProvider<Parameters> for Subnetwork<'_> {
    type Error = SubnetworkError;

    // READ.request
    fn read_request(&mut self, read_request: &ReadRequest<Parameters>) -> Result<(), Self::Error> {
        let data_memory = match data_memory(&mut self.memory, read_request.start_memory_address, read_request.size) {
            Ok(data_memory) => data_memory,
            Err(subnetwork_error) => return Err(subnetwork_error),
        };

        let read_indication = ReadIndication {
            memory_access_service_access_point_address: read_request.memory_access_service_access_point_address,
            destination_address: read_request.destination_address,
            transaction_identifier: read_request.transaction_identifier,
            memory_identifier: read_request.memory_identifier,
            start_memory_address: read_request.start_memory_address,
            size: read_request.size,
            priority: read_request.priority,
            channel: read_request.channel,
            data: Some(&*data_memory),
            result_metadata: SUCCESS,
        };

        match self.user.read_indication(read_indication) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(SubnetworkError::UserError(user_error)),
        }
    }

    // WRITE.request
    fn write_request<Data: AsRef<[u8]>>(&mut self, write_request: &WriteRequest<Parameters, Data>) -> Result<(), Self::Error> {
        let data_memory = match data_memory(&mut self.memory, write_request.start_memory_address, write_request.size) {
            Ok(data_memory) => data_memory,
            Err(subnetwork_error) => return Err(subnetwork_error),
        };

        if write_request.data.as_ref().len() != data_memory.len() {
            return Err(SubnetworkError::DataLengthMismatch);
        }

        data_memory.copy_from_slice(write_request.data.as_ref());

        self.acknowledge(write_request.acknowledge, MemoryAccessResultIndication {
            memory_access_service_access_point_address: write_request.memory_access_service_access_point_address,
            destination_address: write_request.destination_address,
            transaction_identifier: write_request.transaction_identifier,
            memory_identifier: write_request.memory_identifier,
            start_memory_address: write_request.start_memory_address,
            size: write_request.size,
            result_metadata: SUCCESS,
        })
    }

    // READ/MODIFY/WRITE.request
    fn read_modify_write_request<Mask: AsRef<[u8]>, Data: AsRef<[u8]>>(&mut self, read_modify_write_request: &ReadModifyWriteRequest<Parameters, Mask, Data>) -> Result<(), Self::Error> {
        let data_memory = match data_memory(&mut self.memory, read_modify_write_request.start_memory_address, read_modify_write_request.size) {
            Ok(data_memory) => data_memory,
            Err(subnetwork_error) => return Err(subnetwork_error),
        };

        if let Err(read_modify_write_error) = read_modify_write_request.modify(data_memory) {
            return Err(SubnetworkError::ReadModifyWriteError(read_modify_write_error));
        }

        self.acknowledge(read_modify_write_request.acknowledge, MemoryAccessResultIndication {
            memory_access_service_access_point_address: read_modify_write_request.memory_access_service_access_point_address,
            destination_address: read_modify_write_request.destination_address,
            transaction_identifier: read_modify_write_request.transaction_identifier,
            memory_identifier: read_modify_write_request.memory_identifier,
            start_memory_address: read_modify_write_request.start_memory_address,
            size: read_modify_write_request.size,
            result_metadata: SUCCESS,
        })
    }
}

fn run() -> Result<(), &'static str> {
    let mut user = User { data: [0; SIZE], memory_access_result_indications: 0 };
    let mut subnetwork = Subnetwork { memory: [0; MEMORY_LENGTH], user: &mut user };

    // WRITE.request
    let write_request = WriteRequest::<Parameters, [u8; SIZE]> {
        memory_access_service_access_point_address: MEMORY_ACCESS_SERVICE_ACCESS_POINT_ADDRESS,
        destination_address: DESTINATION_ADDRESS,
        transaction_identifier: 1,
        memory_identifier: MEMORY_IDENTIFIER,
        start_memory_address: START_MEMORY_ADDRESS,
        size: SIZE,
        priority: None,
        channel: None,
        data: [0x11, 0x22],
        acknowledge: Some(true),
        authorization: None,
        verification: None,
    };

    if subnetwork.write_request(&write_request).is_err() {
        return Err("write request failed");
    }

    // READ/MODIFY/WRITE.request changes only the bits selected by the Mask.
    let read_modify_write_request = ReadModifyWriteRequest::<Parameters, [u8; SIZE], [u8; SIZE]> {
        memory_access_service_access_point_address: MEMORY_ACCESS_SERVICE_ACCESS_POINT_ADDRESS,
        destination_address: DESTINATION_ADDRESS,
        transaction_identifier: 2,
        memory_identifier: MEMORY_IDENTIFIER,
        start_memory_address: START_MEMORY_ADDRESS,
        size: SIZE,
        mask: [0xF0, 0x0F],
        priority: None,
        channel: None,
        data: [0xAB, 0xCD],
        acknowledge: Some(true),
        authorization: None,
        verification: None,
    };

    if subnetwork.read_modify_write_request(&read_modify_write_request).is_err() {
        return Err("read modify write request failed");
    }

    // READ.request
    let read_request = ReadRequest::<Parameters> {
        memory_access_service_access_point_address: MEMORY_ACCESS_SERVICE_ACCESS_POINT_ADDRESS,
        destination_address: DESTINATION_ADDRESS,
        transaction_identifier: 3,
        memory_identifier: MEMORY_IDENTIFIER,
        start_memory_address: START_MEMORY_ADDRESS,
        size: SIZE,
        priority: None,
        channel: None,
        authorization: None,
    };

    if subnetwork.read_request(&read_request).is_err() {
        return Err("read request failed");
    }

    // A request beyond the memory is rejected.
    let out_of_range_read_request = ReadRequest::<Parameters> {
        memory_access_service_access_point_address: MEMORY_ACCESS_SERVICE_ACCESS_POINT_ADDRESS,
        destination_address: DESTINATION_ADDRESS,
        transaction_identifier: 4,
        memory_identifier: MEMORY_IDENTIFIER,
        start_memory_address: MEMORY_LENGTH,
        size: SIZE,
        priority: None,
        channel: None,
        authorization: None,
    };

    if subnetwork.read_request(&out_of_range_read_request) != Err(SubnetworkError::MemoryAddressOutOfRange) {
        return Err("out of range read request was not rejected");
    }

    // $(0x11 \land \lnot 0xF0) \lor (0xAB \land 0xF0) = 0xA1$ and $(0x22 \land \lnot 0x0F) \lor (0xCD \land 0x0F) = 0x2D$
    if user.data != [0xA1, 0x2D] {
        return Err("unexpected data");
    }

    if user.memory_access_result_indications != 2 {
        return Err("unexpected number of memory access result indications");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("writing_modifying_and_reading_memory: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("writing_modifying_and_reading_memory: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
