use super::*;

fn holder(link: &str) -> Holder {
    Holder::of(
        link,
        &Places {
            tried: Some("/home/user/.cache/drakeflake/try".into()),
            pins: "/home/user/.local/state/drakeflake/pins".into(),
        },
    )
}

#[test]
fn links_are_told_apart_by_where_they_are() {
    let project = Holder::DevShell("/work/site".into());

    assert_eq!(holder("/work/site/.direnv/flake-profile-a1b2"), project);
    assert_eq!(
        holder("/work/site/.direnv/flake-inputs/abc-source"),
        project
    );
    assert_eq!(
        holder("/home/user/.cache/direnv/layouts/site-1/flake-profile"),
        Holder::DevShell("/home/user/.cache/direnv/layouts/site-1".into())
    );
    assert_eq!(
        holder("/nix/var/nix/profiles/system-12-link"),
        Holder::Profile("/nix/var/nix/profiles/system".into())
    );
    assert_eq!(
        holder("/home/user/.local/state/nix/profiles/home-manager-3-link"),
        Holder::Profile("/home/user/.local/state/nix/profiles/home-manager".into())
    );
    assert_eq!(
        holder("/nix/var/nix/profiles/per-user/user/profile-1-link"),
        Holder::Profile("/nix/var/nix/profiles/per-user/user/profile".into())
    );
    assert_eq!(
        holder("/home/user/.cache/drakeflake/try/hello"),
        Holder::Tried
    );
    assert_eq!(holder("{nix-process:12}"), Holder::Running);
    assert_eq!(holder("{censored}"), Holder::Running);
    assert_eq!(holder("/proc/12/maps"), Holder::Running);
    assert_eq!(holder("/run/booted-system"), Holder::Running);

    let pin = "/home/user/.local/state/drakeflake/pins/abc";
    assert_eq!(holder(pin), Holder::Pin(pin.into()));
}

#[test]
fn only_the_names_nh_removes_are_build_results() {
    assert_eq!(
        holder("/work/site/result-dev"),
        Holder::Result("/work/site/result-dev".into())
    );
    assert_eq!(
        holder("/work/site/results"),
        Holder::Other("/work/site/results".into())
    );
    assert_eq!(
        holder("/work/site/system-1-link"),
        Holder::Other("/work/site/system-1-link".into()),
        "a generation outside the profile folders is not cleaned"
    );
}

#[test]
fn old_and_new_nix_name_a_link_differently() {
    let store = "/nix/store/abc-hello";

    assert_eq!(
        parse(&format!("/work/result -> {store}")),
        Some(("/work/result".to_owned(), store))
    );
    assert_eq!(
        parse(&format!(r#""/work/a \"b\" -> c\\d" -> {store}"#)),
        Some((r#"/work/a "b" -> c\d"#.to_owned(), store))
    );
    assert_eq!(parse("finding garbage collector roots..."), None);
}

#[test]
fn without_a_cache_folder_no_link_is_a_tried_package() {
    let places = Places {
        tried: None,
        pins: "/pins".into(),
    };

    assert_eq!(
        Holder::of("/work/site/result", &places),
        Holder::Result("/work/site/result".into())
    );
}
