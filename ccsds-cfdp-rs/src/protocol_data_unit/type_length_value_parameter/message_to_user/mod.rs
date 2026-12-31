pub mod message_to_user;
pub mod message_to_user_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageToUserError {
    InvalidLength,
}

pub const MESSAGE_TO_USER_MAXIMUM_LENGTH: usize = 255;
