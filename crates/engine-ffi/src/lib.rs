use engine_core::{EngineCore, EngineError, TransportState};
use std::ptr;

/// Opaque handle for Java-facing EngineCore.
///
/// This is a zero-sized type that prevents Java code from directly
/// constructing or manipulating the engine. All access must go through
/// C ABI functions below.
#[repr(C)]
pub struct EngineHandle {
    _private: [u8; 0],
}

impl EngineHandle {
    /// Transmute opaque handle to internal EngineCore reference.
    ///
    /// # Safety
    /// - `handle` must be valid and created by `engine_create()`
    /// - Caller must ensure the EngineCore is not dropped while this ref exists
    unsafe fn as_ref(handle: *const Self) -> Option<&'static EngineCore> {
        if handle.is_null() {
            None
        } else {
            Some(&*(handle as *const EngineCore))
        }
    }

    /// Transmute opaque handle to internal mutable EngineCore reference.
    ///
    /// # Safety
    /// - `handle` must be valid and created by `engine_create()`
    /// - Caller must ensure the EngineCore is not dropped while this ref exists
    /// - Caller must ensure no other references exist (no aliasing)
    unsafe fn as_mut(handle: *mut Self) -> Option<&'static mut EngineCore> {
        if handle.is_null() {
            None
        } else {
            Some(&mut *(handle as *mut EngineCore))
        }
    }
}

/// Create a new engine instance.
///
/// Returns an opaque handle that must be passed to all subsequent engine functions.
/// Must be destroyed with `engine_destroy()`.
///
/// # Return value
/// Pointer to opaque engine handle, or null on failure.
#[no_mangle]
pub extern "C" fn engine_create() -> *mut EngineHandle {
    let engine = EngineCore::new();
    Box::into_raw(Box::new(engine)) as *mut EngineHandle
}

/// Create a new engine instance with a specific sample rate.
///
/// # Arguments
/// * `sample_rate` - Desired sample rate in Hz (e.g., 48000)
///
/// # Return value
/// Pointer to opaque engine handle, or null on failure.
#[no_mangle]
pub extern "C" fn engine_create_with_sample_rate(sample_rate: u32) -> *mut EngineHandle {
    if sample_rate == 0 {
        return ptr::null_mut();
    }
    let engine = EngineCore::with_sample_rate(sample_rate);
    Box::into_raw(Box::new(engine)) as *mut EngineHandle
}

/// Start engine playback.
///
/// # Arguments
/// * `handle` - Valid engine handle from `engine_create()`
///
/// # Return value
/// 0 on success, negative error code on failure.
#[no_mangle]
pub extern "C" fn engine_start(handle: *mut EngineHandle) -> i32 {
    unsafe {
        match EngineHandle::as_mut(handle) {
            Some(engine) => engine
                .start()
                .map(|_| 0)
                .map_err(|e| e.code())
                .unwrap_or(-1),
            None => EngineError::InvalidParameter.code(),
        }
    }
}

/// Stop engine playback.
///
/// # Arguments
/// * `handle` - Valid engine handle from `engine_create()`
///
/// # Return value
/// 0 on success, negative error code on failure.
#[no_mangle]
pub extern "C" fn engine_stop(handle: *mut EngineHandle) -> i32 {
    unsafe {
        match EngineHandle::as_mut(handle) {
            Some(engine) => engine.stop().map(|_| 0).map_err(|e| e.code()).unwrap_or(-1),
            None => EngineError::InvalidParameter.code(),
        }
    }
}

/// Get the current transport state.
///
/// # Arguments
/// * `handle` - Valid engine handle from `engine_create()`
///
/// # Return value
/// Transport state: 0 = Stopped, 1 = Playing, 2 = Paused, -1 = Error
#[no_mangle]
pub extern "C" fn engine_get_state(handle: *const EngineHandle) -> i32 {
    unsafe {
        match EngineHandle::as_ref(handle) {
            Some(engine) => match engine.transport().state() {
                TransportState::Stopped => 0,
                TransportState::Playing => 1,
                TransportState::Paused => 2,
            },
            None => -1,
        }
    }
}

/// Get the current frame position.
///
/// # Arguments
/// * `handle` - Valid engine handle from `engine_create()`
///
/// # Return value
/// Current frame position in the transport, or 0 on error.
#[no_mangle]
pub extern "C" fn engine_get_frame_position(handle: *const EngineHandle) -> u64 {
    unsafe {
        EngineHandle::as_ref(handle)
            .map(|engine| engine.transport().frame_position())
            .unwrap_or(0)
    }
}

/// Get the sample rate.
///
/// # Arguments
/// * `handle` - Valid engine handle from `engine_create()`
///
/// # Return value
/// Sample rate in Hz, or 0 on error.
#[no_mangle]
pub extern "C" fn engine_get_sample_rate(handle: *const EngineHandle) -> u32 {
    unsafe {
        EngineHandle::as_ref(handle)
            .map(|engine| engine.sample_rate())
            .unwrap_or(0)
    }
}

/// Destroy an engine instance and free resources.
///
/// # Arguments
/// * `handle` - Valid engine handle from `engine_create()`, or null (safe no-op)
///
/// # Safety
/// After this call, `handle` must not be used again.
#[no_mangle]
pub extern "C" fn engine_destroy(handle: *mut EngineHandle) {
    if !handle.is_null() {
        unsafe {
            let _ = Box::from_raw(handle as *mut EngineCore);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffi_create_engine_returns_valid_handle() {
        let handle = unsafe { engine_create() };
        assert!(!handle.is_null());
        unsafe { engine_destroy(handle) };
    }

    #[test]
    fn ffi_create_with_sample_rate() {
        let handle = unsafe { engine_create_with_sample_rate(44100) };
        assert!(!handle.is_null());
        assert_eq!(unsafe { engine_get_sample_rate(handle) }, 44100);
        unsafe { engine_destroy(handle) };
    }

    #[test]
    fn ffi_create_with_zero_sample_rate_fails() {
        let handle = unsafe { engine_create_with_sample_rate(0) };
        assert!(handle.is_null());
    }

    #[test]
    fn ffi_destroy_null_handle_is_safe() {
        unsafe { engine_destroy(std::ptr::null_mut()) };
    }

    #[test]
    fn ffi_start_stop_cycle() {
        let handle = unsafe { engine_create() };
        assert_eq!(unsafe { engine_get_state(handle) }, 0); // Stopped
        assert_eq!(unsafe { engine_start(handle) }, 0); // Success
        assert_eq!(unsafe { engine_get_state(handle) }, 1); // Playing
        assert_eq!(unsafe { engine_stop(handle) }, 0); // Success
        assert_eq!(unsafe { engine_get_state(handle) }, 0); // Stopped
        unsafe { engine_destroy(handle) };
    }

    #[test]
    fn ffi_operations_on_null_handle() {
        let null_handle = std::ptr::null_mut();
        assert!(unsafe { engine_start(null_handle) } < 0);
        assert!(unsafe { engine_stop(null_handle) } < 0);
        assert_eq!(unsafe { engine_get_state(null_handle) }, -1);
        assert_eq!(unsafe { engine_get_sample_rate(null_handle) }, 0);
        assert_eq!(unsafe { engine_get_frame_position(null_handle) }, 0);
    }
}
