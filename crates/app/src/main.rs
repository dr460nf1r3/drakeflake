mod blur;
mod crash;
mod environment;
#[cfg(target_os = "linux")]
mod global_menu;
#[cfg(not(target_os = "linux"))]
mod global_menu {
    pub const fn available() -> bool {
        false
    }
}
mod graphics;
mod hub;
mod macos;
mod models;
mod quiet_engine;
mod raise;
mod startup;
mod stderr_log;
mod tour_state;
mod window_state;
mod wiring;

use core::time::Duration;
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::Arc;

use hub::Hub;
use models::relay::{OpenNote, Relay};
use qtbridge::QApp;
use startup::Startup;
use wiring::Models;

pub const PROGRAM: &str = "drakeflake";

const UI_LOAD_TIMEOUT: Duration = Duration::from_secs(20);

fn qml_file(file: &str) -> PathBuf {
    let path = std::env::var_os("DRAKEFLAKE_QML_DIR").map_or_else(
        || {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../src/qml")
                .join(file)
        },
        |dir| PathBuf::from(dir).join(file),
    );

    path.canonicalize().unwrap_or(path)
}

pub fn fail_startup(message: &str, hint: Option<&str>, code: i32) -> ! {
    log::error!("{message}");
    log::logger().flush();

    writeln!(
        std::io::stderr(),
        "{PROGRAM}: {message}{}",
        hint.unwrap_or_default()
    )
    .ok();
    #[expect(
        clippy::exit,
        reason = "a failed start ends the process with its own exit code"
    )]
    std::process::exit(code);
}

/// The tray loads the config every minute, so only the app logs it at info.
fn load_config() -> drakeflake_config::Loaded {
    let loaded = drakeflake_config::load();

    if let Ok(path) = drakeflake_config::config_path() {
        log::info!("settings from {}", path.display());
    }

    if loaded.outdated
        && let Err(error) = loaded.config.save()
    {
        log::warn!("the settings keep their old form: {error}");
    }

    loaded
}

/// Returns the controls style and the renderer.
fn prepare_environment(
    start: environment::BeforeThreads,
    level: log::LevelFilter,
) -> (String, graphics::Renderer) {
    environment::start_logging(&start, level);
    crash::install_panic_hook();
    environment::allow_debugger_attach();

    // The style and the renderer are chosen by what these paths hold.
    environment::ensure_qt_paths(&start);
    let style = environment::choose_controls_style(&start);

    let renderer = graphics::choose_renderer(&start, &drakeflake_exec::Context::system());

    environment::allow_qml_file_reads(&start);
    macos::add_kirigami_theme(&start);
    start.end();

    (style, renderer)
}

fn main() {
    if graphics::probe_requested(std::env::args_os()) {
        std::process::exit(graphics::run_probe());
    }

    // The default level first, so loading the config is logged too.
    drakeflake_log::init(PROGRAM, drakeflake_log::DEFAULT_LEVEL);
    let loaded = load_config();

    #[expect(unsafe_code, reason = "the environment is changed only inside")]
    // SAFETY: no thread that reads the environment through C code exists yet,
    // and the token ends before the stderr capture and Qt start one.
    let (style, renderer) = prepare_environment(
        unsafe { environment::BeforeThreads::new() },
        loaded.config.general.log_level,
    );

    stderr_log::capture();
    environment::register_icon_theme();
    macos::prepare();
    blur::prepare();

    let main_qml = qml_file("Main.qml");

    if !main_qml.is_file() {
        fail_startup(
            &format!("{} not found (set DRAKEFLAKE_QML_DIR)", main_qml.display()),
            None,
            1,
        );
    }

    let startup = Startup::from_env(loaded.config);
    let mode =
        drakeflake_config::blur_env_override().unwrap_or_else(|| startup.config().general.blur);

    let launch = startup.launch();
    log::info!(
        "renderer {}, controls style {style}, blur {}, QML {}",
        renderer.as_str(),
        mode.as_str(),
        main_qml.display()
    );

    let hub = Arc::new(Hub::default());
    let relay = Arc::new(Relay::default());

    if let Some(warning) = loaded.warning {
        hub.log_warn(warning);
    }

    if let Some(warning) = startup.warning() {
        hub.log_warn(warning);
    }

    let models = Models::new(&hub, &relay, startup);
    let mut app = QApp::new();

    app.application_name("DrakeFlake");
    models.expose(&mut app);
    macos::register_system_theme();
    app.load_qml_from_file(&hub::qml_path::file_url(&main_qml));
    models.attach(&hub, &relay, launch);

    let listener = join_tray(&hub, &relay);

    blur_windows(mode);

    // If Main.qml never says it is ready, exit with an error instead of running without a window.
    hub.watch_ui(UI_LOAD_TIMEOUT);

    let code = app.run();

    // qtbridge ends the event loop with code 0 when Main.qml cannot be loaded.
    models.check_ui();
    log::info!("event loop ended (exit code {code})");
    drop(listener);

    // Background threads may still run nix and must not touch Qt objects while those are torn down.
    hub.shutdown();
    relay.detach();
    quiet_engine::silence_teardown();
    drop(app);
    drop(models);

    std::process::exit(code);
}

/// Starts the tray and answers it. A second window leaves its requests to the first one.
fn join_tray(hub: &Hub, relay: &Arc<Relay>) -> Option<drakeflake_open::Listener> {
    // A self-test run must leave the tray of the person running it alone.
    if std::env::var_os("DRAKEFLAKE_SELFTEST_DIR").is_some() {
        return None;
    }

    models::settings::tray::start_at_launch(|error| hub.log_error(error.to_string()));

    let relay = Arc::clone(relay);

    drakeflake_open::listen(move |request| relay.open.post(OpenNote::FromTray(request)))
        .inspect_err(|error| log::warn!("the tray cannot reach this window: {error}"))
        .ok()
        .flatten()
}

fn blur_windows(mode: drakeflake_config::BlurMode) {
    if mode != drakeflake_config::BlurMode::Off {
        macos::window::blur_windows();
    }

    blur::apply_startup(mode.into());
}
