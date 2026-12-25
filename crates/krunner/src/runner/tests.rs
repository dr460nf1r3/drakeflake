use std::sync::mpsc;

use drakeflake_evaluate::{Cache, Fresh};
use drakeflake_flake::SystemKind;
use drakeflake_store::PackageIndex;
use zbus::Guid;
use zbus::blocking::{Connection, Proxy};
use zbus::connection::socket::Channel;
use zbus::zvariant::OwnedValue;

use super::*;
use crate::library::Active;

type Answer = (
    String,
    String,
    String,
    i32,
    f64,
    HashMap<String, OwnedValue>,
);

struct Bus {
    client: Connection,
    _server: Connection,
    requests: mpsc::Receiver<OpenRequest>,
    _dir: tempfile::TempDir,
}

impl Bus {
    fn runner(&self) -> Proxy<'_> {
        Proxy::new(&self.client, BUS_NAME, PATH, "org.kde.krunner1").unwrap()
    }
}

/// KRunner and the runner, connected without a bus.
fn bus() -> Bus {
    let dir = tempfile::tempdir().unwrap();
    let cached = dir.path().to_owned();
    let packages = r#"{"firefox":{"v":"128.0","d":"Web browser"}}"#;
    let packages: Fresh<PackageIndex> = packages.parse().unwrap();
    assert!(Cache::at(cached.clone()).store_packages(&packages).saved);

    let (sender, requests) = mpsc::channel();
    let runner = Runner {
        library: Arc::new(Library::new(Box::new(move || {
            Some(Active {
                cache: Cache::at(cached.clone()),
                kind: SystemKind::NixOs,
            })
        }))),
        open: Box::new(move |request| sender.send(request).unwrap()),
        token: Mutex::default(),
        used: Arc::new(Mutex::new(Instant::now())),
    };

    let guid = Guid::generate();
    let (near, far) = Channel::pair();

    let server = Builder::authenticated_socket(far, guid.clone())
        .unwrap()
        .p2p()
        .serve_at(PATH, runner)
        .unwrap()
        .build()
        .unwrap();

    let client = Builder::authenticated_socket(near, guid)
        .unwrap()
        .p2p()
        .build()
        .unwrap();

    Bus {
        client,
        _server: server,
        requests,
        _dir: dir,
    }
}

#[test]
fn krunner_gets_the_matches_in_its_own_types() {
    let bus = bus();
    let runner = bus.runner();

    let config: HashMap<String, OwnedValue> = runner.call("Config", &()).unwrap();
    assert_eq!(i32::try_from(&config["MinLetterCount"]).unwrap(), 3_i32);

    let actions: Vec<(String, String, String)> = runner.call("Actions", &()).unwrap();
    assert_eq!(actions[0].0, COPY);

    let matches: Vec<Answer> = runner.call("Match", &("nix firefox",)).unwrap();
    let [(id, title, icon, group, _, properties)] = matches.as_slice() else {
        panic!("{matches:?}");
    };

    assert_eq!(
        (id.as_str(), title.as_str(), icon.as_str(), *group),
        ("package:firefox", "firefox", "package", 100_i32)
    );
    assert_eq!(
        <&str>::try_from(&properties["subtext"]).unwrap(),
        "128.0 · Web browser"
    );

    runner.call::<_, _, ()>("Teardown", &()).unwrap();
}

#[test]
fn a_run_needs_no_earlier_search_and_uses_the_token_once() {
    let bus = bus();
    let runner = bus.runner();

    runner
        .call_noreply("SetActivationToken", &("token",))
        .unwrap();
    runner
        .call_noreply("Run", &("option:services.openssh.enable", ""))
        .unwrap();
    runner
        .call::<_, _, ()>("Run", &("page:inputs", ""))
        .unwrap();

    let first = bus.requests.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(first.option.unwrap().as_str(), "services.openssh.enable");
    assert_eq!(first.token.as_deref(), Some("token"));

    let second = bus.requests.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(second, drakeflake_open::Section::Inputs.into());
}

#[test]
fn a_bad_match_or_action_opens_nothing() {
    let bus = bus();
    let runner = bus.runner();

    for call in [
        ("run:reboot", ""),
        ("package:hello; reboot", ""),
        ("package:hello", "build"),
        ("page:inputs", COPY),
    ] {
        runner.call::<_, _, ()>("Run", &call).unwrap();
    }

    bus.requests.try_recv().unwrap_err();
}

#[test]
fn the_installed_files_name_the_bus_and_the_path() {
    let plugin = include_str!("../../../../data/org.dr460nf1r3.drakeflake.krunner.desktop");
    let service = include_str!("../../../../data/org.dr460nf1r3.drakeflake.krunner.service");

    assert!(plugin.contains(&format!("DBusRunner-Service={BUS_NAME}\n")));
    assert!(plugin.contains(&format!("DBusRunner-Path={PATH}\n")));
    assert!(service.contains(&format!("Name={BUS_NAME}\n")));
}
