pub mod file_size_sensitive_data_item;
pub mod file_size_sensitive_data_item_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileSizeSensitiveDataItemError {
    InvalidLength,
    InvalidValue,
}

pub const FILE_SIZE_SENSITIVE_DATA_ITEM_SMALL_FILE_LENGTH: usize = 4;
pub const FILE_SIZE_SENSITIVE_DATA_ITEM_LARGE_FILE_LENGTH: usize = 8;
