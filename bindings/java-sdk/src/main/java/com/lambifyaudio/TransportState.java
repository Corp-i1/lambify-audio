package com.lambifyaudio;

/**
 * Transport playback state.
 */
public enum TransportState {
    /**
     * Playback is stopped; position is at 0.
     */
    STOPPED(0),

    /**
     * Playback is active; frames are advancing.
     */
    PLAYING(1),

    /**
     * Playback is paused; position is preserved.
     */
    PAUSED(2);

    private final int code;

    TransportState(int code) {
        this.code = code;
    }

    public int code() {
        return code;
    }

    static TransportState fromCode(int code) {
        return switch (code) {
            case 0 -> STOPPED;
            case 1 -> PLAYING;
            case 2 -> PAUSED;
            default -> throw new IllegalArgumentException("Unknown transport state code: " + code);
        };
    }
}
