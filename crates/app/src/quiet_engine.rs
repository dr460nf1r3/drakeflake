#[expect(
    unsafe_code,
    reason = "declares the Qt function of quiet_engine.cpp (see the call site)"
)]
unsafe extern "C" {
    fn drakeflake_quiet_engine();
}

/// Bindings of open pages read objects that are gone while the engine is taken apart, and Qt logs each one.
pub fn silence_teardown() {
    #[expect(unsafe_code, reason = "one Qt call on the GUI thread")]
    // SAFETY: only `main` calls this, on the GUI thread, while the application still exists.
    unsafe {
        drakeflake_quiet_engine();
    }
}
