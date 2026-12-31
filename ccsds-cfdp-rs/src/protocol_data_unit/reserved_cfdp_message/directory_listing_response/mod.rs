pub mod directory_listing_response;
pub mod directory_listing_response_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectoryListingResponseError {
    InvalidLength,
    LengthMismatch,
    InvalidSpare,
}

pub const DIRECTORY_LISTING_RESPONSE_MINIMUM_LENGTH: usize = 3;
pub const DIRECTORY_LISTING_RESPONSE_MAXIMUM_LENGTH: usize = 250;

pub const LISTING_RESPONSE_CODE_SUCCESSFUL: u8 = 0;
pub const LISTING_RESPONSE_CODE_UNSUCCESSFUL: u8 = 1;

/// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListingResponseCode {
    Successful,
    Unsuccessful,
}

impl TryFrom<u8> for ListingResponseCode {
    type Error = u8;

    /// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
    fn try_from(listing_response_code: u8) -> Result<Self, Self::Error> {
        match listing_response_code {
            LISTING_RESPONSE_CODE_SUCCESSFUL => Ok(ListingResponseCode::Successful),
            LISTING_RESPONSE_CODE_UNSUCCESSFUL => Ok(ListingResponseCode::Unsuccessful),
            _ => Err(listing_response_code),
        }
    }
}

impl From<ListingResponseCode> for u8 {
    /// CCSDS 727.0-B-5 - 6.3.4.2 Directory Listing Response
    fn from(listing_response_code: ListingResponseCode) -> u8 {
        match listing_response_code {
            ListingResponseCode::Successful => LISTING_RESPONSE_CODE_SUCCESSFUL,
            ListingResponseCode::Unsuccessful => LISTING_RESPONSE_CODE_UNSUCCESSFUL,
        }
    }
}
