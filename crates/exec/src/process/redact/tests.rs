use super::*;

#[test]
fn userinfo_and_query_values_are_hidden() {
    assert_eq!(
        redact_urls("https://user:token@host.example/a/b?token=abc&x=1#frag"),
        "https://***@host.example/a/b?token=***&x=***#frag"
    );
    assert_eq!(
        redact_urls("git ls-remote ssh://git@host:22/repo.git"),
        "git ls-remote ssh://***@host:22/repo.git"
    );
}

#[test]
fn text_without_credentials_is_kept() {
    assert_eq!(
        redact_urls("github:NixOS/nixpkgs/nixos-unstable"),
        "github:NixOS/nixpkgs/nixos-unstable"
    );
    assert_eq!(
        redact_urls("https://example.org/a/b"),
        "https://example.org/a/b"
    );
    assert_eq!(redact_urls("a\n  b"), "a b");
}

#[test]
fn urls_inside_longer_arguments_are_found() {
    assert_eq!(
        redact_urls("fetchTarball \"https://u:p@h.example/x.tar.gz?token=s"),
        "fetchTarball \"https://***@h.example/x.tar.gz?token=***"
    );
}

#[test]
fn output_keeps_its_lines_and_hides_credentials() {
    assert_eq!(
        redact_output("fatal: https://user:token@host.example/r.git\n  not found\n"),
        "fatal: https://***@host.example/r.git\n  not found\n"
    );
    assert_eq!(redact_output(""), "");
}

#[test]
fn generated_urls_keep_no_secrets_and_redact_once() {
    let schemes = ["https", "http", "git+ssh", "github"];
    let users = ["", "user:pass@", "pass@", "a:b:pass@"];
    let hosts = ["host.example", "10.0.0.1:8080", "[::1]"];
    let tails = [
        "",
        "/",
        "/a/b",
        "/a?token=pass",
        "?x=pass&y",
        "/p?k=pass#frag",
    ];

    for scheme in schemes {
        for user in users {
            for host in hosts {
                for tail in tails {
                    let text = format!("fetching {scheme}://{user}{host}{tail} now");
                    let once = redact_urls(&text);

                    assert!(!once.contains("pass"), "{text:?} -> {once:?}");
                    assert_eq!(redact_urls(&once), once, "{text:?}");
                    assert_eq!(redact_output(&once), once, "{text:?}");
                }
            }
        }
    }
}
