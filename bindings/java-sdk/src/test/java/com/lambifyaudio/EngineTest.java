package com.lambifyaudio;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.DisplayName;

import static org.junit.jupiter.api.Assertions.*;

/**
 * Unit tests for the Engine wrapper class.
 */
@DisplayName("Engine")
class EngineTest {
    
    private Engine engine;

    @BeforeEach
    void setUp() throws AudioEngineException {
        engine = new Engine();
    }

    void tearDown() {
        if (engine != null) {
            engine.close();
        }
    }

    @Test
    @DisplayName("creates with default sample rate")
    void testCreateDefault() {
        assertNotNull(engine);
        assertEquals(48000, engine.getSampleRate());
    }

    @Test
    @DisplayName("creates with custom sample rate")
    void testCreateCustomSampleRate() throws AudioEngineException {
        try (Engine e = new Engine(44100)) {
            assertEquals(44100, e.getSampleRate());
        }
    }

    @Test
    @DisplayName("rejects invalid sample rate")
    void testCreateInvalidSampleRate() {
        assertThrows(AudioEngineException.class, () -> new Engine(0));
        assertThrows(AudioEngineException.class, () -> new Engine(-1));
    }

    @Test
    @DisplayName("starts with default state STOPPED")
    void testInitialState() {
        assertEquals(TransportState.STOPPED, engine.getState());
    }

    @Test
    @DisplayName("starts playback")
    void testStart() throws AudioEngineException {
        engine.start();
        assertEquals(TransportState.PLAYING, engine.getState());
    }

    @Test
    @DisplayName("stops playback")
    void testStop() throws AudioEngineException {
        engine.start();
        engine.stop();
        assertEquals(TransportState.STOPPED, engine.getState());
        assertEquals(0, engine.getFramePosition()); // position resets on stop
    }

    @Test
    @DisplayName("cannot start while already playing")
    void testCannotStartWhilePlaying() throws AudioEngineException {
        engine.start();
        assertThrows(AudioEngineException.class, engine::start);
    }

    @Test
    @DisplayName("cannot stop while stopped")
    void testCannotStopWhileStopped() {
        assertThrows(AudioEngineException.class, engine::stop);
    }

    @Test
    @DisplayName("closes safely")
    void testClose() {
        engine.close();
        assertTrue(engine.isClosed());
    }

    @Test
    @DisplayName("close is idempotent")
    void testCloseIdempotent() {
        engine.close();
        engine.close(); // Should not throw
        assertTrue(engine.isClosed());
    }

    @Test
    @DisplayName("throws on operation after close")
    void testThrowsAfterClose() {
        engine.close();
        assertThrows(IllegalStateException.class, engine::start);
        assertThrows(IllegalStateException.class, engine::stop);
        assertThrows(IllegalStateException.class, engine::getState);
    }

    @Test
    @DisplayName("works with try-with-resources")
    void testTryWithResources() {
        assertDoesNotThrow(() -> {
            try (Engine e = new Engine()) {
                e.start();
                assertEquals(TransportState.PLAYING, e.getState());
            } // Auto-closes
        });
    }

    @Test
    @DisplayName("toString works before close")
    void testToStringOpen() {
        String s = engine.toString();
        assertNotNull(s);
        assertTrue(s.contains("Engine"));
    }

    @Test
    @DisplayName("toString works after close")
    void testToStringClosed() {
        engine.close();
        String s = engine.toString();
        assertEquals("Engine(closed)", s);
    }
}
