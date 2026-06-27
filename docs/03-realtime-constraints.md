# Real-Time Constraints

## Forbidden on the audio thread

- Heap allocation
- Blocking I/O
- Locks with unbounded wait time
- Heavy logging
- Java callbacks

## Required behavior

- Deterministic buffer processing
- Preallocated internal state
- Stable timing under load
- Explicit underrun reporting

## Performance targets

- Low latency first
- No glitching during normal playback
- Predictable shutdown and restart