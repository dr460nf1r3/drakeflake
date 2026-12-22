use std::io::Write as _;
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};

#[must_use = "the path is only computed, nothing is written there"]
pub fn crash_log_path() -> Option<PathBuf> {
    drakeflake_fs::cache_dir()
        .ok()
        .map(|root| root.join("crash.log"))
}

pub fn install_panic_hook() {
    std::panic::set_hook(Box::new(hook(std::panic::take_hook(), crash_log_path)));
}

fn hook(
    next: impl Fn(&PanicHookInfo<'_>) + Send + Sync + 'static,
    crash_log: impl Fn() -> Option<PathBuf> + Send + Sync + 'static,
) -> impl Fn(&PanicHookInfo<'_>) + Send + Sync + 'static {
    move |info| {
        log::error!(target: drakeflake_log::PANIC_TARGET, "{info}");
        if let Some(path) = crash_log() {
            write_crash_log(&path, info);
        }

        next(info);
    }
}

fn write_crash_log(path: &Path, info: &PanicHookInfo<'_>) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }

    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let thread = std::thread::current();
        let since_epoch = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();

        writeln!(
            file,
            "[{}.{:09}] panic in thread {}: {info}\n{}",
            since_epoch.as_secs(),
            since_epoch.subsec_nanos(),
            thread.name().unwrap_or("?"),
            std::backtrace::Backtrace::force_capture()
        )
        .ok();
    }
}

#[cfg(test)]
mod tests;
