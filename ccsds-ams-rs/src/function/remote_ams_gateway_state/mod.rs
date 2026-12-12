pub mod remote_ams_gateway_state;

/// CCSDS 735.1-B-1 - 4.4.1 Overview
pub const NUMBER_OF_NEIGHBORS_MAXIMUM: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteAmsGatewayStateError {
    InvalidNumberOfNeighbors,
    NeighborPoolFull,
    PetitionPoolFull,
    DestinationModulePoolFull,
    NotedModulePoolFull,
    NotedInvitationPoolFull,
}

/// CCSDS 735.1-B-1 - 4.4.1 Overview
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkConfiguration {
    Mesh,
    Tree,
}

/// CCSDS 735.1-B-1 - 4.4.2.1 Initial Declaration
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownNeighbor<Neighbor> {
    pub neighbor: Neighbor,
    pub continuum_number: u16,
}

/// CCSDS 735.1-B-1 - 3.1.22.5 Additional Comments
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubscriptionSpecification {
    pub subject_number: i16,
    pub continuum_number: u16,
    pub unit_number: u16,
    pub role_number: u8,
}

/// CCSDS 735.1-B-1 - 4.4.1 Overview
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Petition {
    pub subscription_specification: SubscriptionSpecification,
    pub source_gateway_set: u64,
    pub destination_gateway_set: u64,
}

/// CCSDS 735.1-B-1 - 4.4.1 Overview
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DestinationModule {
    pub subscription_specification: SubscriptionSpecification,
    pub unit_number: u16,
    pub module_number: u8,
}

/// CCSDS 735.1-B-1 - 4.4.9 Forwarding of Published Messages via RAMS
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotedModuleRole {
    pub unit_number: u16,
    pub module_number: u8,
    pub role_number: u8,
}
