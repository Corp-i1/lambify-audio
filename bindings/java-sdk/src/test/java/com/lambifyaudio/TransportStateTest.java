package com.lambifyaudio;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.DisplayName;

import static org.junit.jupiter.api.Assertions.*;

/**
 * Unit tests for TransportState enum.
 */
@DisplayName("TransportState")
class TransportStateTest {

    @Test
    @DisplayName("has all expected states")
    void testStateValues() {
        assertNotNull(TransportState.STOPPED);
        assertNotNull(TransportState.PLAYING);
        assertNotNull(TransportState.PAUSED);
    }

    @Test
    @DisplayName("stopped code is 0")
    void testStoppedCode() {
        assertEquals(0, TransportState.STOPPED.code());
    }

    @Test
    @DisplayName("playing code is 1")
    void testPlayingCode() {
        assertEquals(1, TransportState.PLAYING.code());
    }

    @Test
    @DisplayName("paused code is 2")
    void testPausedCode() {
        assertEquals(2, TransportState.PAUSED.code());
    }

    @Test
    @DisplayName("converts from code to state")
    void testFromCode() {
        assertEquals(TransportState.STOPPED, TransportState.fromCode(0));
        assertEquals(TransportState.PLAYING, TransportState.fromCode(1));
        assertEquals(TransportState.PAUSED, TransportState.fromCode(2));
    }

    @Test
    @DisplayName("rejects invalid code")
    void testFromCodeInvalid() {
        assertThrows(IllegalArgumentException.class, () -> TransportState.fromCode(-1));
        assertThrows(IllegalArgumentException.class, () -> TransportState.fromCode(99));
    }
}
