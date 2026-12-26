use core::time::Duration;
use std::sync::Mutex;

use super::{SHORT_TIMEOUT, system};

static WRITTEN: Written = Written(Mutex::new(Vec::new()));

struct Written(Mutex<Vec<(log::Level, String)>>);

impl log::Log for Written {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        let line = (record.level(), record.args().to_string());
        self.0.lock().unwrap().push(line);
    }

    fn flush(&self) {}
}

#[test]
fn a_cancelled_run_is_no_warning() {
    log::set_logger(&WRITTEN).unwrap();
    log::set_max_level(log::LevelFilter::Info);

    let context = system();
    context.cancel();
    context.command("sleep", ["71"], SHORT_TIMEOUT).unwrap_err();

    system()
        .command("sleep", ["72"], Duration::from_millis(100))
        .unwrap_err();

    let written = WRITTEN.0.lock().unwrap().clone();
    let level_of = |command: &str| {
        written
            .iter()
            .find(|(_, line)| line.starts_with(command))
            .map(|(level, _)| *level)
    };

    assert_eq!(level_of("sleep 71"), None);
    assert_eq!(level_of("sleep 72"), Some(log::Level::Warn));
}
