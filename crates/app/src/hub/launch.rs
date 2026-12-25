use core::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::sync::Arc;

use super::Hub;

pub fn launch(hub: &Arc<Hub>, name: &str, job: impl FnOnce(&Arc<Hub>) + Send + 'static) {
    let owner = Arc::clone(hub);
    let label = name.to_owned();

    let spawned = std::thread::Builder::new()
        .name(format!("df-{name}"))
        .spawn(move || {
            let outcome = catch_unwind(AssertUnwindSafe(|| job(&owner)));

            if outcome.is_err() {
                let log = crate::crash::crash_log_path()
                    .map_or_else(|| "the log".to_owned(), |path| path.display().to_string());

                owner.log_error(format!(
                    "Internal error in background task \"{label}\". See {log}"
                ));
            }
        });

    match spawned {
        Ok(_) => log::trace!("started background task {name}"),
        Err(err) => hub.log_error(format!("Cannot start background task \"{name}\": {err}")),
    }
}
