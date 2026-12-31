pub mod flow_label;
pub mod flow_label_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowLabelError {
    InvalidLength,
}

pub const FLOW_LABEL_MAXIMUM_LENGTH: usize = 255;
