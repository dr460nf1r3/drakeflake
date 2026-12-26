use std::sync::mpsc;

use drakeflake_evaluate::{Cache, Fresh};
use drakeflake_flake::SystemKind;
use drakeflake_store::PackageIndex;
use zbus::connection::socket::Channel;
use zbus::{Connection, Guid, OwnedVariant, Proxy, block_on};

use super::*;
use crate::library::Active;

type Answer = (
    String,
    String,
    String,
    i32,
    f64,
    HashMap<String, OwnedVariant>,
);

struct Bus {
    client: Connection,
    _server: Connection,
    requests: mpsc::Receiver<OpenRequest>,
    _dir: tempfile::TempDir,
}

impl Bus {
    fn runner(&self) -> Proxy<'_> {
        block_on(Proxy::new(&self.client, BUS_NAME, PATH, "org.kde.krunner1")).unwrap()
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

    let server = block_on(
        Builder::authenticated_socket(far, guid.clone())
            .p2p()
            .serve_at(PATH, runner)
            .build(),
    )
    .unwrap();

    let client = block_on(Builder::authenticated_socket(near, guid).p2p().build()).unwrap();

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

    let config: HashMap<String, OwnedVariant> = block_on(runner.call("Config", &())).unwrap();
    assert_eq!(i32::try_from(&config["MinLetterCount"]).unwrap(), 3_i32);

    let actions: Vec<(String, String, String)> = block_on(runner.call("Actions", &())).unwrap();
    assert_eq!(actions[0].0, COPY);

    let matches: Vec<Answer> = block_on(runner.call("Match", &("nix firefox",))).unwrap();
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

    block_on(runner.call::<_, _, ()>("Teardown", &())).unwrap();
}

#[test]
fn a_run_needs_no_earlier_search_and_uses_the_token_once() {
    let bus = bus();
    let runner = bus.runner();

    block_on(runner.call_noreply("SetActivationToken", &("token",))).unwrap();
    block_on(runner.call_noreply("Run", &("option:services.openssh.enable", ""))).unwrap();
    block_on(runner.call::<_, _, ()>("Run", &("page:inputs", ""))).unwrap();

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
        block_on(runner.call::<_, _, ()>("Run", &call)).unwrap();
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
