# Java API

## Purpose

Provide a clean control API for Java applications while keeping audio processing in Rust.

## Initial surface

- engine lifecycle
- playback control
- routing configuration
- diagnostics access
- status events

## API rules

- Keep public types stable and explicit.
- Avoid exposing real-time internals directly.
- Prefer immutable configuration objects.