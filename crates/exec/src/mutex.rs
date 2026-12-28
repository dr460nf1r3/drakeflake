use std::sync::{Mutex, MutexGuard, PoisonError};

/// Locks also after a panic of another holder, since the guarded data stays usable.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
