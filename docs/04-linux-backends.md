# Linux Backends

## Primary backend

PipeWire is the primary v1 backend.

## Fallback backend

ALSA is the fallback backend.

## Backend responsibilities

- device enumeration
- stream creation
- sample rate negotiation
- buffer size negotiation
- hot-plug handling
- routing compatibility reporting