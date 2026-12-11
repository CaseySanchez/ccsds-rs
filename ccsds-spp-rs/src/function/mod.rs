pub mod packet_assembly_function;
pub mod packet_transfer_function;
pub mod packet_reception_function;
pub mod packet_extraction_function;

/// CCSDS 133.0-B-2 - 5.2 Protocol Configuration Parameters
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceType {
    PacketService,
    OctetStringService,
}

/// CCSDS 133.0-B-2 - 2.2.2 Summary of Services
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceAccessPoint {
    PacketService {
        application_process_identifier: u16,
    },
    OctetStringService {
        application_process_identifier: u16,
    },
}

impl ServiceAccessPoint {
    /// CCSDS 133.0-B-2 - 2.2.2 Summary of Services
    pub fn application_process_identifier(&self) -> u16 {
        match self {
            ServiceAccessPoint::PacketService { application_process_identifier } => *application_process_identifier,
            ServiceAccessPoint::OctetStringService { application_process_identifier } => *application_process_identifier,
        }
    }

    /// CCSDS 133.0-B-2 - 5.2 Protocol Configuration Parameters
    pub fn service_type(&self) -> ServiceType {
        match self {
            ServiceAccessPoint::PacketService { .. } => ServiceType::PacketService,
            ServiceAccessPoint::OctetStringService { .. } => ServiceType::OctetStringService,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::ServiceAccessPoint;
    use crate::function::ServiceType;

    #[test]
    fn identifies_service_access_point() {
        let packet_service = ServiceAccessPoint::PacketService { application_process_identifier: 0x123 };
        let octet_string_service = ServiceAccessPoint::OctetStringService { application_process_identifier: 0x124 };

        assert_eq!(packet_service.application_process_identifier(), 0x123);
        assert_eq!(packet_service.service_type(), ServiceType::PacketService);
        assert_eq!(octet_string_service.application_process_identifier(), 0x124);
        assert_eq!(octet_string_service.service_type(), ServiceType::OctetStringService);
    }
}
