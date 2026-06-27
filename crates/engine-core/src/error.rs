use thiserror::Error;

/// Result type for engine operations.
pub type EngineResult<T> = Result<T, EngineError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum EngineError {
    #[error("engine is not running")]
    NotRunning,

    #[error("engine is already running")]
    AlreadyRunning,

    #[error("invalid state transition")]
    InvalidStateTransition,

    #[error("buffer underrun")]
    Underrun,

    #[error("invalid parameter")]
    InvalidParameter,

    #[error("backend error")]
    BackendError,

    #[error("resource unavailable")]
    ResourceUnavailable,
}

impl EngineError {
    /// Convert to a C-compatible error code for FFI boundary.
    /// Codes are negative to match C conventions.
    pub fn code(self) -> i32 {
        match self {
            EngineError::NotRunning => -1,
            EngineError::AlreadyRunning => -2,
            EngineError::InvalidStateTransition => -3,
            EngineError::Underrun => -4,
            EngineError::InvalidParameter => -5,
            EngineError::BackendError => -6,
            EngineError::ResourceUnavailable => -7,
        }
    }

    /// Convert from C error code back to EngineError.
    pub fn from_code(code: i32) -> Option<Self> {
        match code {
            -1 => Some(EngineError::NotRunning),
            -2 => Some(EngineError::AlreadyRunning),
            -3 => Some(EngineError::InvalidStateTransition),
            -4 => Some(EngineError::Underrun),
            -5 => Some(EngineError::InvalidParameter),
            -6 => Some(EngineError::BackendError),
            -7 => Some(EngineError::ResourceUnavailable),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_codes_are_stable() {
        assert_eq!(EngineError::NotRunning.code(), -1);
        assert_eq!(EngineError::Underrun.code(), -4);
    }

    #[test]
    fn error_roundtrip() {
        let err = EngineError::InvalidParameter;
        let code = err.code();
        assert_eq!(EngineError::from_code(code), Some(err));
    }
}
