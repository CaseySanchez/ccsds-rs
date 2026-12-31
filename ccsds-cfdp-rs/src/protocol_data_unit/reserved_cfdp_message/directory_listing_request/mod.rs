pub mod directory_listing_request;
pub mod directory_listing_request_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectoryListingRequestError {
    InvalidLength,
    LengthMismatch,
}

pub const DIRECTORY_LISTING_REQUEST_MINIMUM_LENGTH: usize = 2;
pub const DIRECTORY_LISTING_REQUEST_MAXIMUM_LENGTH: usize = 250;
