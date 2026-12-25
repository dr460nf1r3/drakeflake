use crate::{OptionDecl, OptionIndex};

fn index() -> OptionIndex {
    let names = [
        "fileSystems",
        "fileSystems.<name>.device",
        "networking.hostName",
        "nginx.hosts",
        "nginx.hosts.<name>.listen",
        "nginx.hosts.<name>.listen.*.port",
        "nginx.hosts.<name>.locations",
        "nginx.hosts.<name>.locations.<name>.root",
        "nginx.hosts.<name>.root",
        "nginx.pools",
        "nginx.pools.*.size",
        "nginx.run",
        "nginx.run.<function body>.x",
        "users.users",
        "users.users.<name>.shell",
        "users.users.<name>.uid",
    ];

    OptionIndex::from_entries(
        names
            .into_iter()
            .map(|name| OptionDecl {
                name: name.into(),
                templated: name.contains(['<', '*']),
                read_only: name == "users.users.<name>.uid",
                ..OptionDecl::default()
            })
            .collect(),
    )
}

#[test]
fn a_concrete_name_finds_its_documentation() {
    let index = index();
    let cases = [
        ("users.users.alice.shell", Some("users.users.<name>.shell")),
        (
            "users.users.\"a.b\".shell",
            Some("users.users.<name>.shell"),
        ),
        ("users.users.alice", Some("users.users.<name>")),
        (
            "nginx.hosts.\"example.org\".locations.\"/\".root",
            Some("nginx.hosts.<name>.locations.<name>.root"),
        ),
        ("users.users.alice.nope", None),
        ("users.users.", None),
        ("users.users.<name>.shell", None),
        ("networking.hostName", None),
        ("nginx.run.x.x", None),
        ("", None),
    ];

    for (name, expected) in cases {
        assert_eq!(index.documented(name).as_deref(), expected, "{name}");
    }

    assert!(index.is_entry("users.users.alice"));
    assert!(!index.is_entry("users.users.alice.shell"));
    assert!(index.described("users.users.alice").is_none());
    assert_eq!(
        index
            .described("fileSystems.\"/data\".device")
            .unwrap()
            .name,
        "fileSystems.<name>.device"
    );
}

#[test]
fn entries_are_edited_at_the_innermost_option_that_is_known() {
    let index = index();
    let cases = [
        ("users.users", Some("users.users")),
        ("users.users.<name>.shell", Some("users.users")),
        ("users.users.alice.shell", Some("users.users")),
        (
            "nginx.hosts.<name>.locations.<name>.root",
            Some("nginx.hosts"),
        ),
        (
            "nginx.hosts.\"example.org\".locations.\"/\".root",
            Some("nginx.hosts.\"example.org\".locations"),
        ),
        ("nginx.hosts.beta.root", Some("nginx.hosts")),
        ("nginx.pools", None),
        ("nginx.run", None),
        ("networking.hostName", None),
    ];

    for (name, expected) in cases {
        assert_eq!(index.entry_parent(name), expected, "{name}");
    }
}

#[test]
fn a_typed_name_is_completed_inside_its_entry() {
    let index = index();
    let completions =
        |typed: &str| -> Vec<String> { index.completions(typed).map(|(name, _)| name).collect() };

    assert_eq!(
        completions("users.users.alice.sh"),
        ["users.users.alice.shell"]
    );
    assert_eq!(
        completions("nginx.hosts.\"a.b\"."),
        [
            "nginx.hosts.\"a.b\".listen",
            "nginx.hosts.\"a.b\".locations",
            "nginx.hosts.\"a.b\".root"
        ]
    );

    for typed in ["users.users.alice", "users.users.sh", "networking.host", ""] {
        assert_eq!(completions(typed).len(), 0, "{typed}");
    }
}

#[test]
fn fields_leave_out_what_a_form_cannot_set() {
    let index = index();
    let fields = |parent: &str| -> Vec<&str> {
        index.entry_fields(parent).map(|field| field.path).collect()
    };

    assert_eq!(fields("nginx.hosts"), ["listen", "locations", "root"]);
    assert_eq!(fields("nginx.hosts.beta.locations"), ["root"]);
    assert_eq!(fields("users.users"), ["shell"]);
    assert_eq!(fields("nginx.pools").len(), 0);
}
