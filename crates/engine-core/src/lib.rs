pub mod error;
pub mod transport;

pub use error::{EngineError, EngineResult};
pub use transport::{Transport, TransportState};

/// Core audio engine.
/// 
/// Manages transport state and coordinates with backends.
/// This struct is intentionally simple for Phase 0; graph and routing logic
/// will be added in Phase 1.
///
/// Must remain real-time safe:
/// - No allocations in the hot path
/// - All state is pre-allocated
/// - Deterministic state transitions
#[derive(Debug)]
pub struct EngineCore {
    transport: Transport,
}

impl EngineCore {
    /// Create a new EngineCore with default sample rate (48 kHz).
    pub fn new() -> Self {
        Self::with_sample_rate(48000)
    }

    /// Create a new EngineCore with a specific sample rate.
    pub fn with_sample_rate(sample_rate: u32) -> Self {
        Self {
            transport: Transport::new(sample_rate),
        }
    }

    /// Get reference to the transport control.
    pub fn transport(&self) -> &Transport {
        &self.transport
    }

    /// Get mutable reference to the transport control.
    pub fn transport_mut(&mut self) -> &mut Transport {
        &mut self.transport
    }

    /// Start playback.
    pub fn start(&mut self) -> EngineResult<()> {
        self.transport.start()
    }

    /// Stop playback.
    pub fn stop(&mut self) -> EngineResult<()> {
        self.transport.stop()
    }

    /// Get the sample rate.
    pub fn sample_rate(&self) -> u32 {
        self.transport.sample_rate()
    }
}

impl Default for EngineCore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_core_creates_with_default_sample_rate() {
        let engine = EngineCore::new();
        assert_eq!(engine.sample_rate(), 48000);
    }

    #[test]
    fn engine_core_creates_with_custom_sample_rate() {
        let engine = EngineCore::with_sample_rate(44100);
        assert_eq!(engine.sample_rate(), 44100);
    }

    #[test]
    fn engine_core_start_stop_cycle() {
        let mut engine = EngineCore::new();
        assert!(engine.start().is_ok());
        assert_eq!(engine.transport().state(), TransportState::Playing);
        assert!(engine.stop().is_ok());
        assert_eq!(engine.transport().state(), TransportState::Stopped);
    }

    #[test]
    fn engine_core_default_impl() {
        let engine = EngineCore::default();
        assert_eq!(engine.sample_rate(), 48000);
    }
}
