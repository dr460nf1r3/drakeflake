#[cfg(target_os = "linux")]
mod hit;
#[cfg(target_os = "linux")]
mod index;
#[cfg(target_os = "linux")]
mod library;
#[cfg(target_os = "linux")]
mod query;
#[cfg(target_os = "linux")]
mod runner;

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    drakeflake_log::init(env!("CARGO_BIN_NAME"), drakeflake_log::DEFAULT_LEVEL);
    drakeflake_log::set_level(drakeflake_config::load().config.general.log_level);

    match runner::serve() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            drakeflake_log::error!("cannot answer KRunner: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn main() {}
