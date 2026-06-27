# Java SDK README

## Lambify Audio - Java SDK

The Java SDK provides high-level bindings to the native Rust audio engine.

### Building

```bash
mvn clean package
```

### Testing

```bash
mvn test
```

### Usage

```java
import com.lambifyaudio.*;

public class AudioExample {
    public static void main(String[] args) throws AudioEngineException {
        try (Engine engine = new Engine(48000)) {
            System.out.println("Sample rate: " + engine.getSampleRate());
            
            engine.start();
            System.out.println("State: " + engine.getState());
            
            Thread.sleep(1000);
            
            engine.stop();
            System.out.println("Final position: " + engine.getFramePosition());
        } catch (AudioEngineException e) {
            System.err.println("Audio error: " + e.getMessage());
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
        }
    }
}
```

### API

#### `Engine`

Main entry point for audio engine control.

- `Engine()` - Create with default sample rate (48 kHz)
- `Engine(int sampleRate)` - Create with custom sample rate
- `void start()` - Start playback
- `void stop()` - Stop playback
- `TransportState getState()` - Get current state (STOPPED/PLAYING/PAUSED)
- `long getFramePosition()` - Get current frame position
- `int getSampleRate()` - Get sample rate in Hz
- `void close()` - Close and free resources

#### `TransportState`

Enum representing playback state:
- `STOPPED` - No playback, position at 0
- `PLAYING` - Active playback
- `PAUSED` - Paused but position preserved

#### `AudioEngineException`

Thrown when engine operations fail.

### JNI Binding

The Java SDK communicates with the native Rust engine via JNI. The native library (`lambify_audio.so`/`.dll`/`.dylib`) must be available on the library path.

### Real-time Safety

The native audio thread is completely isolated from Java code. All control operations are safe and will not trigger garbage collection or allocations on the audio thread.

### Requirements

- Java 21+
- Maven 3.8+
- Native lambify-audio library built from Rust
