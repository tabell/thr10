pub mod codec;
pub mod io;
pub mod model;
pub mod ops;
pub mod protocol;

pub use model::thr10::{
    AmpState, CabState, CompressorState, DelayState, GateState, ModulationState, ReverbState,
    THR10State,
};
pub use model::{diff_state, merge_state};

use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Device not found: {}", path.display())]
    DeviceNotFound { path: PathBuf },

    #[error("Device disconnected")]
    DeviceDisconnected,

    #[error("Invalid SysEx dump size: expected {expected}, got {got}")]
    InvalidDumpSize { expected: usize, got: usize },

    #[error("Checksum mismatch: expected {expected:#04x}, got {got:#04x}")]
    ChecksumMismatch { expected: u8, got: u8 },

    #[error("Parse error at line {line}: {message}")]
    ParseError { line: usize, message: String },

    #[error("Unknown variant: {value:?}")]
    UnknownVariant { value: String },
}
