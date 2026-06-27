use crate::error::{EngineError, EngineResult};

/// Transport playback state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportState {
    Stopped,
    Playing,
    Paused,
}

/// Transport controls basic playback state.
///
/// Must remain allocation-free and deterministic.
/// All state transitions are validated before execution.
#[derive(Debug)]
pub struct Transport {
    state: TransportState,
    frame_position: u64,
    sample_rate: u32,
}

impl Transport {
    /// Create a new Transport in Stopped state.
    pub fn new(sample_rate: u32) -> Self {
        Self {
            state: TransportState::Stopped,
            frame_position: 0,
            sample_rate,
        }
    }

    /// Get current transport state.
    pub fn state(&self) -> TransportState {
        self.state
    }

    /// Get current frame position.
    pub fn frame_position(&self) -> u64 {
        self.frame_position
    }

    /// Get sample rate in Hz.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Start playback from current position.
    pub fn start(&mut self) -> EngineResult<()> {
        match self.state {
            TransportState::Stopped | TransportState::Paused => {
                self.state = TransportState::Playing;
                Ok(())
            }
            TransportState::Playing => Err(EngineError::AlreadyRunning),
        }
    }

    /// Pause playback, preserving position.
    pub fn pause(&mut self) -> EngineResult<()> {
        match self.state {
            TransportState::Playing => {
                self.state = TransportState::Paused;
                Ok(())
            }
            TransportState::Paused | TransportState::Stopped => {
                Err(EngineError::InvalidStateTransition)
            }
        }
    }

    /// Stop playback and reset position to 0.
    pub fn stop(&mut self) -> EngineResult<()> {
        match self.state {
            TransportState::Playing | TransportState::Paused => {
                self.state = TransportState::Stopped;
                self.frame_position = 0;
                Ok(())
            }
            TransportState::Stopped => Err(EngineError::InvalidStateTransition),
        }
    }

    /// Advance frame position by frames (called from audio thread).
    /// Real-time safe: no allocations, no locks.
    pub fn advance_frames(&mut self, frames: u32) {
        if self.state == TransportState::Playing {
            self.frame_position = self.frame_position.saturating_add(frames as u64);
        }
    }

    /// Seek to a new frame position.
    pub fn seek(&mut self, position: u64) -> EngineResult<()> {
        if self.state == TransportState::Stopped {
            self.frame_position = position;
            Ok(())
        } else {
            // Cannot seek while playing/paused to maintain determinism
            Err(EngineError::InvalidStateTransition)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transport_starts_in_stopped_state() {
        let transport = Transport::new(48000);
        assert_eq!(transport.state(), TransportState::Stopped);
        assert_eq!(transport.frame_position(), 0);
        assert_eq!(transport.sample_rate(), 48000);
    }

    #[test]
    fn transport_stopped_to_playing() {
        let mut transport = Transport::new(48000);
        assert!(transport.start().is_ok());
        assert_eq!(transport.state(), TransportState::Playing);
    }

    #[test]
    fn transport_playing_to_paused() {
        let mut transport = Transport::new(48000);
        transport.start().unwrap();
        assert!(transport.pause().is_ok());
        assert_eq!(transport.state(), TransportState::Paused);
    }

    #[test]
    fn transport_paused_to_playing() {
        let mut transport = Transport::new(48000);
        transport.start().unwrap();
        transport.pause().unwrap();
        assert!(transport.start().is_ok());
        assert_eq!(transport.state(), TransportState::Playing);
    }

    #[test]
    fn transport_playing_to_stopped() {
        let mut transport = Transport::new(48000);
        transport.start().unwrap();
        assert!(transport.stop().is_ok());
        assert_eq!(transport.state(), TransportState::Stopped);
        assert_eq!(transport.frame_position(), 0); // position resets
    }

    #[test]
    fn transport_cannot_start_while_playing() {
        let mut transport = Transport::new(48000);
        transport.start().unwrap();
        assert_eq!(transport.start(), Err(EngineError::AlreadyRunning));
    }

    #[test]
    fn transport_cannot_pause_while_stopped() {
        let mut transport = Transport::new(48000);
        assert_eq!(transport.pause(), Err(EngineError::InvalidStateTransition));
    }

    #[test]
    fn transport_advances_frames_while_playing() {
        let mut transport = Transport::new(48000);
        transport.start().unwrap();
        transport.advance_frames(512);
        assert_eq!(transport.frame_position(), 512);
        transport.advance_frames(512);
        assert_eq!(transport.frame_position(), 1024);
    }

    #[test]
    fn transport_does_not_advance_frames_while_paused() {
        let mut transport = Transport::new(48000);
        transport.start().unwrap();
        transport.pause().unwrap();
        transport.advance_frames(512);
        assert_eq!(transport.frame_position(), 0); // no change
    }

    #[test]
    fn transport_seek_only_in_stopped_state() {
        let mut transport = Transport::new(48000);
        assert!(transport.seek(1000).is_ok());
        assert_eq!(transport.frame_position(), 1000);

        transport.start().unwrap();
        assert_eq!(
            transport.seek(2000),
            Err(EngineError::InvalidStateTransition)
        );
    }

    #[test]
    fn transport_saturates_on_overflow() {
        let mut transport = Transport::new(48000);
        transport.state = TransportState::Playing;
        transport.frame_position = u64::MAX - 100;
        transport.advance_frames(200);
        assert_eq!(transport.frame_position(), u64::MAX); // saturated
    }
}
