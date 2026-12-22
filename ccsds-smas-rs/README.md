# ccsds-smas-rs

Implements the [CCSDS 852.0-M-1 Spacecraft Onboard Interface Services - Subnetwork Memory Access Service](https://ccsds.org/publications/magentabooks/entry/3297/) standard.

## Dependencies

None. CCSDS 852.0-M-1 contains no normative references (1.7).

## Modules

| Name | Description |
| --- | --- |
| [service](./src/service/) | Implements the READ.request, READ.indication, WRITE.request, READ/MODIFY/WRITE.request, and MEMORY_ACCESS_RESULT.indication primitives (3.2) and the provider and user traits of the Subnetwork Memory Access Service. |
| [service_data_unit](./src/service_data_unit/) | Implements the Data (3.1.9) and Mask (3.1.8) parameters. |

## Examples

The service is a pair of traits. The protocol providing the service implements `MemoryAccessServiceProvider`, and the user implements `MemoryAccessServiceUser`. `ReadModifyWriteRequest::modify` applies the Mask and Data to the memory (3.2.5.4). The caller defines the type of each service parameter that the document leaves to the implementation.

### Writing, Modifying, and Reading Memory

```rust
use ccsds_smas_rs::service::memory_access_service::MemoryAccessServiceParameters;
use ccsds_smas_rs::service::memory_access_service::memory_access_service_provider::MemoryAccessServiceProvider;
use ccsds_smas_rs::service::memory_access_service::memory_access_service_user::MemoryAccessServiceUser;
use ccsds_smas_rs::service::memory_access_service::primitive::memory_access_result_indication::MemoryAccessResultIndication;
use ccsds_smas_rs::service::memory_access_service::primitive::read_indication::ReadIndication;
use ccsds_smas_rs::service::memory_access_service::primitive::read_modify_write_request::ReadModifyWriteRequest;
use ccsds_smas_rs::service::memory_access_service::primitive::read_request::ReadRequest;
use ccsds_smas_rs::service::memory_access_service::primitive::write_request::WriteRequest;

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

struct User {
    data: [u8; 2],
}

impl MemoryAccessServiceUser<Parameters> for User {
    type Error = ();

    // READ.indication
    fn read_indication<Data: AsRef<[u8]>>(&mut self, read_indication: ReadIndication<Parameters, Data>) -> Result<(), Self::Error> {
        match read_indication.data {
            Some(data) => self.data.copy_from_slice(data.as_ref()),
            None => return Err(()),
        }

        Ok(())
    }

    // MEMORY_ACCESS_RESULT.indication
    fn memory_access_result_indication(&mut self, _memory_access_result_indication: MemoryAccessResultIndication<Parameters>) -> Result<(), Self::Error> {
        Ok(())
    }
}

// The protocol providing the service. This one holds the memory at the destination.
struct Subnetwork<'u> {
    memory: [u8; 8],
    user: &'u mut User,
}

impl MemoryAccessServiceProvider<Parameters> for Subnetwork<'_> {
    type Error = ();

    // READ.request
    fn read_request(&mut self, read_request: &ReadRequest<Parameters>) -> Result<(), Self::Error> {
        let data_start = read_request.start_memory_address;
        let data_end = data_start + read_request.size;

        self.user.read_indication(ReadIndication {
            memory_access_service_access_point_address: read_request.memory_access_service_access_point_address,
            destination_address: read_request.destination_address,
            transaction_identifier: read_request.transaction_identifier,
            memory_identifier: read_request.memory_identifier,
            start_memory_address: read_request.start_memory_address,
            size: read_request.size,
            priority: read_request.priority,
            channel: read_request.channel,
            data: Some(&self.memory[data_start..data_end]),
            result_metadata: 0,
        })
    }

    // WRITE.request
    fn write_request<Data: AsRef<[u8]>>(&mut self, write_request: &WriteRequest<Parameters, Data>) -> Result<(), Self::Error> {
        let data_start = write_request.start_memory_address;
        let data_end = data_start + write_request.size;

        self.memory[data_start..data_end].copy_from_slice(write_request.data.as_ref());

        Ok(())
    }

    // READ/MODIFY/WRITE.request
    fn read_modify_write_request<Mask: AsRef<[u8]>, Data: AsRef<[u8]>>(&mut self, read_modify_write_request: &ReadModifyWriteRequest<Parameters, Mask, Data>) -> Result<(), Self::Error> {
        let data_start = read_modify_write_request.start_memory_address;
        let data_end = data_start + read_modify_write_request.size;

        match read_modify_write_request.modify(&mut self.memory[data_start..data_end]) {
            Ok(()) => Ok(()),
            Err(_read_modify_write_error) => Err(()),
        }
    }
}

let mut user = User { data: [0; 2] };
let mut subnetwork = Subnetwork { memory: [0; 8], user: &mut user };

assert_eq!(subnetwork.write_request(&WriteRequest {
    memory_access_service_access_point_address: 0x01,
    destination_address: 0x10,
    transaction_identifier: 1,
    memory_identifier: 0,
    start_memory_address: 2,
    size: 2,
    priority: None,
    channel: None,
    data: [0x11, 0x22],
    acknowledge: None,
    authorization: None,
    verification: None,
}), Ok(()));

// Only the bits selected by the mask change.
assert_eq!(subnetwork.read_modify_write_request(&ReadModifyWriteRequest {
    memory_access_service_access_point_address: 0x01,
    destination_address: 0x10,
    transaction_identifier: 2,
    memory_identifier: 0,
    start_memory_address: 2,
    size: 2,
    mask: [0xF0, 0x0F],
    priority: None,
    channel: None,
    data: [0xAB, 0xCD],
    acknowledge: None,
    authorization: None,
    verification: None,
}), Ok(()));

assert_eq!(subnetwork.read_request(&ReadRequest {
    memory_access_service_access_point_address: 0x01,
    destination_address: 0x10,
    transaction_identifier: 3,
    memory_identifier: 0,
    start_memory_address: 2,
    size: 2,
    priority: None,
    channel: None,
    authorization: None,
}), Ok(()));

assert_eq!(user.data, [0xA1, 0x2D]);
```
