pub mod multiplexer_access_point_multiplexing_function;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiplexerAccessPointMultiplexingFunctionError {
    MultiplexerAccessPointChannelsAbsent,
    UnmanagedMultiplexerAccessPointChannel,
}
