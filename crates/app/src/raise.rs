use core::ffi::{CStr, c_char};
use std::ffi::CString;

#[expect(
    unsafe_code,
    reason = "declares the Qt function of raise.cpp (see the call site)"
)]
unsafe extern "C" {
    fn drakeflake_raise_window(token: *const c_char);
}

/// Brings the window to the front. Wayland allows it only with the token of a click.
pub fn raise_window(token: Option<String>) {
    crate::macos::window::activate_app();

    let token = token.and_then(|token| CString::new(token).ok());

    #[expect(unsafe_code, reason = "one Qt call on the GUI thread")]
    // SAFETY: the token outlives the call, which copies it, and null means none. The caller is a
    // slot, so this runs on the GUI thread, where Qt changes the same variable by itself.
    unsafe {
        drakeflake_raise_window(token.as_deref().map_or(core::ptr::null(), CStr::as_ptr));
    }
}
