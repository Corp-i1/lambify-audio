# FFI Contract

## Boundary rules

- Expose opaque handles across the boundary.
- Make ownership explicit for every handle.
- Provide `create`, `start`, `stop`, and `destroy` operations.
- Avoid passing owned buffers by value unless unavoidable.

## Threading rules

- The audio thread must not call into Java.
- Java callbacks must be marshalled onto a safe thread.
- Native state transitions must be serialized.

## Error handling

- Return structured error codes or tagged result objects.
- Map native failures into Java exceptions at the edge.