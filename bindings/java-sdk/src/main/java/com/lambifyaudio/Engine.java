package com.lambifyaudio;

/**
 * High-performance audio engine for Java applications.
 *
 * The engine manages audio playback, transport control, and real-time scheduling.
 * All audio I/O is handled off-thread; this class provides safe control operations.
 *
 * <h2>Usage</h2>
 * <pre>
 * try (Engine engine = new Engine()) {
 *     engine.start();
 *     Thread.sleep(1000);
 *     engine.stop();
 * } catch (AudioEngineException e) {
 *     System.err.println("Audio error: " + e.getMessage());
 * }
 * </pre>
 *
 * <h2>Real-time safety</h2>
 * The native audio thread is completely safe from Java callbacks and allocations.
 * Control operations (start, stop) may block briefly but never allocate on the audio thread.
 */
public class Engine implements AutoCloseable {
    static {
        try {
            // Load native library
            System.loadLibrary("lambify_audio");
        } catch (UnsatisfiedLinkError e) {
            throw new ExceptionInInitializerError(
                "Failed to load lambify-audio native library: " + e.getMessage()
            );
        }
    }

    private long nativeHandle;
    private volatile boolean closed = false;

    /**
     * Create a new engine with default sample rate (48 kHz).
     *
     * @throws AudioEngineException if engine creation fails
     */
    public Engine() throws AudioEngineException {
        this(48000);
    }

    /**
     * Create a new engine with a specific sample rate.
     *
     * @param sampleRate sample rate in Hz (e.g., 44100, 48000)
     * @throws AudioEngineException if engine creation fails or sample rate is invalid
     */
    public Engine(int sampleRate) throws AudioEngineException {
        if (sampleRate <= 0) {
            throw new AudioEngineException("Sample rate must be positive", -5);
        }

        this.nativeHandle = nativeEngineCreate(sampleRate);
        if (this.nativeHandle == 0) {
            throw new AudioEngineException("Failed to create audio engine");
        }
    }

    /**
     * Start audio playback.
     *
     * @throws AudioEngineException if engine is not in valid state or already playing
     * @throws IllegalStateException if engine has been closed
     */
    public void start() throws AudioEngineException {
        checkNotClosed();
        int code = nativeEngineStart(nativeHandle);
        AudioEngineException err = AudioEngineException.fromCode(code);
        if (err != null) throw err;
    }

    /**
     * Stop audio playback and reset position to 0.
     *
     * @throws AudioEngineException if engine is not in valid state
     * @throws IllegalStateException if engine has been closed
     */
    public void stop() throws AudioEngineException {
        checkNotClosed();
        int code = nativeEngineStop(nativeHandle);
        AudioEngineException err = AudioEngineException.fromCode(code);
        if (err != null) throw err;
    }

    /**
     * Get current transport state.
     *
     * @return current state (STOPPED, PLAYING, or PAUSED)
     * @throws IllegalStateException if engine has been closed
     */
    public TransportState getState() {
        checkNotClosed();
        int code = nativeEngineGetState(nativeHandle);
        return TransportState.fromCode(code);
    }

    /**
     * Get current frame position.
     *
     * @return frame position in the transport
     * @throws IllegalStateException if engine has been closed
     */
    public long getFramePosition() {
        checkNotClosed();
        return nativeEngineGetFramePosition(nativeHandle);
    }

    /**
     * Get the sample rate.
     *
     * @return sample rate in Hz
     * @throws IllegalStateException if engine has been closed
     */
    public int getSampleRate() {
        checkNotClosed();
        return nativeEngineGetSampleRate(nativeHandle);
    }

    /**
     * Close the engine and free all resources.
     *
     * Safe to call multiple times.
     */
    @Override
    public void close() {
        if (!closed && nativeHandle != 0) {
            nativeEngineDestroy(nativeHandle);
            nativeHandle = 0;
            closed = true;
        }
    }

    /**
     * Check if engine is closed.
     *
     * @return true if engine has been closed
     */
    public boolean isClosed() {
        return closed;
    }

    private void checkNotClosed() {
        if (closed) {
            throw new IllegalStateException("Engine has been closed");
        }
    }

    // ===== Native JNI methods =====

    private native long nativeEngineCreate(int sampleRate);

    private native int nativeEngineStart(long handle);

    private native int nativeEngineStop(long handle);

    private native int nativeEngineGetState(long handle);

    private native long nativeEngineGetFramePosition(long handle);

    private native int nativeEngineGetSampleRate(long handle);

    private native void nativeEngineDestroy(long handle);

    @Override
    public String toString() {
        if (closed) {
            return "Engine(closed)";
        }
        try {
            return String.format("Engine(state=%s, position=%d, sampleRate=%d)",
                    getState(), getFramePosition(), getSampleRate());
        } catch (Exception e) {
            return "Engine(error: " + e.getMessage() + ")";
        }
    }
}
