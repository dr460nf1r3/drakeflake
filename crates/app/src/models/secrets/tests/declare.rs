use std::path::Path;

use drakeflake_file::ManagedStateExt as _;
use drakeflake_flake::SopsScope;
use drakeflake_state::{InputMode, ManagedState};

use super::super::declare::{DeclareError, Host, Request, Setting, settings};
use super::super::planned::declares;
use super::*;
use crate::hub::{Capabilities, PlacedScope};

fn scope(user: Option<&str>) -> PlacedScope {
    PlacedScope {
        scope: SopsScope {
            user: user.map(ToOwned::to_owned),
            format: "yaml".to_owned(),
            ..SopsScope::default()
        },
        file: Some("/flake/default.yaml".into()),
    }
}

fn host() -> Declared {
    Declared {
        secrets: vec![secret("borg", "borg", Some("default.yaml"))],
        scopes: vec![scope(None), scope(Some("alice"))],
        users: vec!["alice".into(), "nginx".into(), "root".into()],
        logins: vec!["alice".into()],
        groups: vec!["wheel".into()],
        services: vec!["nginx".into(), "getty@".into()],
        agenix: false,
    }
}

fn files() -> Vec<SecretFile> {
    vec![
        file("default.yaml", Format::Yaml, &["wifi/home", "borg"]),
        file("secrets/web.json", Format::Json, &["cert"]),
        file("secrets/app.env", Format::Dotenv, &["TOKEN"]),
        file("secrets/my app.yaml", Format::Yaml, &["x"]),
    ]
}

fn request(file: &str, keys: &[&str], name: &str) -> Request {
    Request {
        file: format!("/flake/{file}"),
        keys: keys.iter().map(|key| (*key).to_owned()).collect(),
        name: name.to_owned(),
        ..Request::default()
    }
}

fn staged_from(
    request: &Request,
    declared: &Declared,
    folder: Option<&str>,
) -> Result<Vec<Setting>, DeclareError> {
    settings(
        request,
        &Host {
            declared,
            planned: &Planned::default(),
            files: &files(),
            folder: folder.map(Path::new),
            whole_system: true,
        },
    )
}

fn staged(request: &Request) -> Result<Vec<Setting>, DeclareError> {
    staged_from(request, &host(), Some(""))
}

fn plan(settings: Vec<Setting>) -> ManagedState {
    ManagedState {
        options: settings
            .into_iter()
            .filter_map(|(name, value)| Some((name, value?)))
            .collect(),
        ..ManagedState::default()
    }
}

fn texts(settings: Vec<Setting>) -> Vec<(String, String)> {
    plan(settings)
        .options
        .into_iter()
        .map(|(name, value)| (name.to_string(), value.input))
        .collect()
}

fn pair(name: &str, input: &str) -> (String, String) {
    (name.to_owned(), input.to_owned())
}

#[test]
fn a_secret_with_only_defaults_is_an_entry_without_a_priority() {
    let set = staged(&request("default.yaml", &["wifi/home"], "wifi/home")).unwrap();
    let plan = plan(set);
    let entry = &plan.options["sops.secrets.\"wifi/home\""];

    assert_eq!(plan.options.len(), 1);
    assert_eq!((entry.priority, entry.mode), (None, InputMode::Expression));
    assert!(
        plan.render()
            .unwrap()
            .contains("sops.secrets.\"wifi/home\" = ({ });")
    );
}

#[test]
fn only_what_differs_from_sops_nix_is_written() {
    let request = Request {
        owner: "nginx".into(),
        group: "wheel".into(),
        mode: "0440".into(),
        path: "/etc/cert".into(),
        units: vec!["nginx.service".into()],
        ..request("secrets/web.json", &["cert"], "tls")
    };

    assert_eq!(
        texts(staged(&request).unwrap()),
        [
            pair("sops.secrets.tls.format", "json"),
            pair("sops.secrets.tls.group", "wheel"),
            pair("sops.secrets.tls.key", "cert"),
            pair("sops.secrets.tls.mode", "0440"),
            pair("sops.secrets.tls.owner", "nginx"),
            pair("sops.secrets.tls.path", "/etc/cert"),
            pair("sops.secrets.tls.restartUnits", "[ \"nginx.service\" ]"),
            pair("sops.secrets.tls.sopsFile", "./secrets/web.json"),
        ]
    );
}

#[test]
fn another_default_key_is_written_over() {
    let mut declared = host();
    declared.scopes[0].scope.key = Some("shared".into());

    let set = staged_from(
        &request("default.yaml", &["wifi/home"], "wifi/home"),
        &declared,
        Some(""),
    );

    assert_eq!(
        texts(set.unwrap()),
        [pair("sops.secrets.\"wifi/home\".key", "wifi/home")]
    );
}

#[test]
fn a_file_without_single_keys_is_one_secret() {
    let set = staged(&request("secrets/app.env", &[], "app")).unwrap();

    assert_eq!(
        texts(set),
        [
            pair("sops.secrets.app.format", "dotenv"),
            pair("sops.secrets.app.sopsFile", "./secrets/app.env"),
        ]
    );
}

#[test]
fn the_file_is_named_from_the_folder_of_the_generated_file() {
    let request = request("secrets/web.json", &["cert"], "cert");
    let set = staged_from(&request, &host(), Some("hosts/alpha")).unwrap();

    assert!(texts(set).contains(&pair(
        "sops.secrets.cert.sopsFile",
        "../../secrets/web.json"
    )));
    assert_eq!(
        staged_from(&request, &host(), None),
        Err(DeclareError::Outside)
    );
}

#[test]
fn home_manager_gets_its_own_entry_and_no_owner() {
    let mut request = Request {
        user: Some("alice".into()),
        path: "%r/wifi".into(),
        ..request("default.yaml", &["wifi/home"], "wifi")
    };

    assert_eq!(
        texts(staged(&request).unwrap()),
        [
            pair(
                "home-manager.users.alice.sops.secrets.wifi.key",
                "wifi/home"
            ),
            pair("home-manager.users.alice.sops.secrets.wifi.path", "%r/wifi"),
        ]
    );

    request.owner = "alice".into();
    assert_eq!(staged(&request), Err(DeclareError::SystemOnly));

    request.owner.clear();
    request.user = Some("bob".into());
    assert_eq!(staged(&request), Err(DeclareError::NoModule));
}

#[test]
fn a_home_on_its_own_is_the_scope_of_its_user() {
    let staged = |request: &Request| {
        settings(
            request,
            &Host {
                declared: &host(),
                planned: &Planned::default(),
                files: &files(),
                folder: Some(Path::new("")),
                whole_system: false,
            },
        )
    };

    let mut request = Request {
        path: "%r/wifi".into(),
        ..request("default.yaml", &["wifi/home"], "wifi/home")
    };

    assert_eq!(
        texts(staged(&request).unwrap()),
        [pair("sops.secrets.\"wifi/home\".path", "%r/wifi")]
    );

    request.owner = "alice".into();
    assert_eq!(staged(&request), Err(DeclareError::SystemOnly));
}

#[test]
fn the_dialogs_learn_whether_a_secret_can_have_an_owner() {
    let json = |kind| host::host_json(None, Capabilities::here(kind));

    assert_eq!(json(SystemKind::NixOs)["whole_system"], true);
    assert_eq!(json(SystemKind::Home)["whole_system"], false);
}

#[test]
fn what_nix_or_sops_would_refuse_is_refused_first() {
    let good = request("default.yaml", &["wifi/home"], "wifi");

    let with = |change: fn(&mut Request)| {
        let mut request = good.clone();
        change(&mut request);
        staged(&request).unwrap_err()
    };

    assert_eq!(with(|to| to.mode = "888".into()), DeclareError::Mode);
    assert_eq!(with(|to| to.mode = "44".into()), DeclareError::Mode);
    assert_eq!(with(|to| to.path = "run/x".into()), DeclareError::Path);
    assert_eq!(with(|to| to.path = "%r/x".into()), DeclareError::Path);
    assert_eq!(with(|to| to.file = "/etc/x".into()), DeclareError::NoFile);
    assert!(matches!(
        with(|to| to.owner = "eve".into()),
        DeclareError::Unknown(_)
    ));
    assert!(matches!(
        with(|to| to.units = vec!["getty@.service".into()]),
        DeclareError::Unknown(_)
    ));
    assert!(matches!(
        with(|to| to.keys = vec!["gone".into()]),
        DeclareError::NoKey(_)
    ));

    for name in ["", "../x", "/x", "a//b", "a\nb"] {
        let refused = staged(&request("default.yaml", &["wifi/home"], name));
        assert!(matches!(refused, Err(DeclareError::Name(_))), "{name:?}");
    }

    assert!(matches!(
        staged(&request("secrets/my app.yaml", &["x"], "x")),
        Err(DeclareError::FileName(_))
    ));
}

#[test]
fn all_keys_keep_their_names_and_a_taken_one_stops_them() {
    let mut declared = host();
    let request = request("default.yaml", &["wifi/home", "borg"], "ignored");

    assert_eq!(
        staged_from(&request, &declared, Some("")),
        Err(DeclareError::Taken(vec!["borg".into()]))
    );

    declared.secrets.clear();
    let set = staged_from(&request, &declared, Some("")).unwrap();
    assert_eq!(set.len(), 2);
}

#[test]
fn a_staged_secret_uses_its_key_before_the_system_has_it() {
    let declared = host();
    let files = files();
    let request = request("default.yaml", &["wifi/home"], "wifi");
    let plan = plan(staged(&request).unwrap());
    let planned = Planned::of(&plan, &files, Some(&declared), Some(Path::new("")));

    assert!(declares(&planned.new, &SecretName::new(None, "wifi")));

    let found = rows::search(&files, Some(&declared.secrets), &planned, "");
    let row = &found["rows"][0];

    assert_eq!(row["unused"], serde_json::json!([]));
    assert_eq!(row["secrets"][1]["name"], "wifi");
    assert_eq!(row["secrets"][1]["staged"], true);
    assert_eq!(row["secrets"][1]["managed"], true);
    assert_eq!(row["secrets"][0]["managed"], false);
}

#[test]
fn a_staged_file_is_found_again_from_its_path() {
    let request = request("secrets/web.json", &["cert"], "cert");
    let folder = Path::new("hosts");
    let plan = plan(staged_from(&request, &host(), Some("hosts")).unwrap());
    let planned = Planned::of(&plan, &files(), Some(&host()), Some(folder));

    assert_eq!(
        planned.new[0].file.as_deref(),
        Some(Path::new("/flake/secrets/web.json"))
    );
    assert_eq!(planned.new[0].secret.format, "json");
}
