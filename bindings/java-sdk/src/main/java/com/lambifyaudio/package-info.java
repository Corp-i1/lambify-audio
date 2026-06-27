/**
 * Lambify Audio Java SDK
 *
 * High-performance audio engine bindings for Java applications.
 *
 * <h2>Core Classes</h2>
 * <ul>
 *   <li>{@link com.lambifyaudio.Engine} - Main audio engine control</li>
 *   <li>{@link com.lambifyaudio.TransportState} - Playback state enum</li>
 *   <li>{@link com.lambifyaudio.AudioEngineException} - Engine error type</li>
 * </ul>
 *
 * <h2>Quick Start</h2>
 * <pre>
 * try (Engine engine = new Engine(48000)) {
 *     engine.start();
 *     // Audio is now playing
 * } catch (AudioEngineException e) {
 *     e.printStackTrace();
 * }
 * </pre>
 *
 * <h2>Real-time Safety</h2>
 * The native audio thread is completely safe from Java allocations and callbacks.
 * All operations in this package are safe to call from any Java thread.
 *
 * @see com.lambifyaudio.Engine
 * @see com.lambifyaudio.TransportState
 * @see com.lambifyaudio.AudioEngineException
 */
package com.lambifyaudio;
