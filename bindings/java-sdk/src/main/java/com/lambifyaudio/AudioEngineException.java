package com.lambifyaudio;

/**
 * Base exception for audio engine errors.
 * 
 * Maps native error codes to meaningful Java exceptions.
 */
public class AudioEngineException extends Exception {
    private final int errorCode;

    public AudioEngineException(String message) {
        this(message, 0);
    }

    public AudioEngineException(String message, int errorCode) {
        super(message);
        this.errorCode = errorCode;
    }

    public AudioEngineException(String message, Throwable cause) {
        super(message, cause);
        this.errorCode = 0;
    }

    public int getErrorCode() {
        return errorCode;
    }

    /**
     * Convert native error code to AudioEngineException.
     *
     * @param code Native error code (negative values indicate error)
     * @return AudioEngineException with appropriate message, or null if code indicates success
     */
    static AudioEngineException fromCode(int code) {
        return switch (code) {
            case 0 -> null; // Success, no exception
            case -1 -> new AudioEngineException("Engine is not running", code);
            case -2 -> new AudioEngineException("Engine is already running", code);
            case -3 -> new AudioEngineException("Invalid state transition", code);
            case -4 -> new AudioEngineException("Audio buffer underrun", code);
            case -5 -> new AudioEngineException("Invalid parameter", code);
            case -6 -> new AudioEngineException("Backend error", code);
            case -7 -> new AudioEngineException("Resource unavailable", code);
            default -> new AudioEngineException("Unknown error: " + code, code);
        };
    }
}
