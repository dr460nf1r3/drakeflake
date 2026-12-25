use super::*;

#[derive(Clone, Copy)]
enum Plain {
    Keep,
    Encode,
}

fn captured(success: bool, stdout: &str, stderr: &str) -> Captured {
    Captured::new(Some(i32::from(!success)), stdout.into(), stderr.to_owned())
}

#[test]
fn ls_remote_failures_show_the_last_line_of_git() {
    let cases = [
        (
            captured(
                false,
                "",
                "remote: Not Found\nfatal: repository 'x' not found\n",
            ),
            Err("fatal: repository 'x' not found".to_owned()),
        ),
        (
            captured(
                false,
                "",
                "git@example.org: Permission denied (publickey).\nfatal: Could not read from remote repository.\n\nPlease make sure you have the correct access rights\nand the repository exists.\n",
            ),
            Err("git@example.org: Permission denied (publickey).".to_owned()),
        ),
        (
            captured(
                false,
                "",
                "fatal: Could not read from remote repository.\n\nPlease make sure you have the correct access rights\nand the repository exists.\n",
            ),
            Err("fatal: Could not read from remote repository.".to_owned()),
        ),
        (
            captured(false, "", "  \n"),
            Err("git ls-remote failed".to_owned()),
        ),
        (
            captured(false, "", ""),
            Err("git ls-remote failed".to_owned()),
        ),
        (
            captured(true, "", ""),
            Err("main not found upstream".to_owned()),
        ),
        (
            captured(
                true,
                "1111111111111111111111111111111111111111\trefs/heads/main\n",
                "warning: redirecting",
            ),
            Ok("1111111111111111111111111111111111111111".to_owned()),
        ),
    ];

    for (run, expected) in cases {
        let found = ls_remote_rev(&run, Some("main")).map_err(|error| error.to_string());
        assert_eq!(found, expected, "{run:?}");
    }

    assert_eq!(
        ls_remote_rev(&captured(true, "", ""), None).map_err(|error| error.to_string()),
        Err("HEAD not found upstream".to_owned())
    );
}

#[test]
fn the_remote_is_listed_without_any_prompt() {
    use drakeflake_exec::testing::{ScriptedRunner, success};

    let rev = "1111111111111111111111111111111111111111";
    let (runner, exec) =
        ScriptedRunner::answering(vec![Ok(success(&format!("{rev}\trefs/heads/main\n")))]);

    let found = remote_rev(&exec, "https://example.org/r.git", Some("main"));
    assert_eq!(found.unwrap(), rev);

    let calls = runner.calls();
    let [call] = calls.as_slice() else {
        panic!("{calls:?}");
    };

    assert_eq!(call.program, "git");
    assert_eq!(
        call.args,
        ["ls-remote", "--", "https://example.org/r.git", "main"]
    );
    assert!(
        call.env
            .contains(&("GIT_TERMINAL_PROMPT".into(), "0".into()))
    );
    assert_eq!(call.env.len(), 4);
}

#[test]
fn an_http_error_fails_the_tarball_check() {
    use drakeflake_exec::testing::{ScriptedRunner, failure};

    let message = "curl: (22) The requested URL returned error: 404";
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(failure(message))]);

    let error = immutable_link(&exec, "https://example.org/alpha.tar.gz").unwrap_err();

    assert!(error.to_string().contains(message), "{error}");
    assert!(runner.calls()[0].has_arg("--fail"));
    assert_eq!(runner.calls()[0].args[0], "-q");
}

#[test]
fn the_ssh_command_of_the_user_is_kept() {
    use drakeflake_exec::testing::{ScriptedRunner, failure, success};

    let answers = vec![Ok(success("ssh -i key\n")), Ok(failure(""))];
    let (_, exec) = ScriptedRunner::answering(answers);

    let commands = [
        ssh_command(&exec, Some("ssh -v".into())).unwrap(),
        ssh_command(&exec, None).unwrap(),
        ssh_command(&exec, None).unwrap(),
    ];

    assert_eq!(
        commands,
        [
            "ssh -v -oBatchMode=yes",
            "ssh -i key -oBatchMode=yes",
            "ssh -oBatchMode=yes"
        ]
    );
}

#[test]
fn refs_are_matched_branch_tag_then_literal() {
    let output = "1111111111111111111111111111111111111111\trefs/tags/v2\n2222222222222222222222222222222222222222\trefs/pull/1/head\nnot a ref line\n";

    assert_eq!(
        pick_rev(output, Some("v2")).as_deref(),
        Some("1111111111111111111111111111111111111111")
    );

    assert_eq!(
        pick_rev(output, Some("refs/pull/1/head")).as_deref(),
        Some("2222222222222222222222222222222222222222")
    );

    let both = "3333333333333333333333333333333333333333\trefs/tags/main\n4444444444444444444444444444444444444444\trefs/heads/main\n";
    assert_eq!(
        pick_rev(both, Some("main")).as_deref(),
        Some("4444444444444444444444444444444444444444")
    );
}

#[test]
fn an_unlisted_ref_has_no_revision() {
    let output = "5555555555555555555555555555555555555555\trefs/remotes/origin/main\n6666666666666666666666666666666666666666\trefs/remotes/fork/main\n";
    assert_eq!(pick_rev(output, Some("main")), None);
    assert_eq!(pick_rev("garbage without tabs\n", Some("main")), None);
    assert_eq!(
        ls_remote_rev(&captured(true, output, ""), Some("main")).map_err(|error| error.to_string()),
        Err("main not found upstream".to_owned())
    );
}

#[test]
fn the_immutable_link_after_the_last_redirect_wins() {
    let headers = "HTTP/2 301\r\n\
        Link: <https://a.example/first.tar.gz?rev=1>; rel=\"immutable\"\r\n\
        location: https://b.example\r\n\
        \r\n\
        HTTP/2 200\r\n\
        LINK: <https://b.example/docs>; rel=\"help\", <https://b.example/second.tar.gz?rev=2>; rel=\"immutable\"\r\n";

    assert_eq!(
        parse_immutable_link(headers).as_deref(),
        Some("https://b.example/second.tar.gz?rev=2")
    );
    assert_eq!(
        parse_immutable_link("link: <https://x.example/help>; rel=\"help\"\r\n"),
        None
    );
    assert_eq!(
        parse_immutable_link("link: https://x.example/no-brackets; rel=\"immutable\"\r\n"),
        None
    );
    assert_eq!(
        parse_immutable_link("x-link: <https://x.example/a>; rel=\"immutable\"\r\n"),
        None
    );
}

#[test]
fn commas_inside_link_urls_do_not_split_entries() {
    let headers = "HTTP/2 200\r\n\
        Link: <https://x.example/a,b.tar.gz?rev=1>; rel=\"immutable\", <https://x.example/help>; rel=\"help\"\r\n";

    assert_eq!(
        parse_immutable_link(headers).as_deref(),
        Some("https://x.example/a,b.tar.gz?rev=1")
    );
}

#[test]
fn url_parts() {
    let url = "https://releases.nixos.org/nixos/unstable/nixos-26.11pre1.c593/nixexprs.tar.zst?rev=c593&lastModified=17";

    assert_eq!(
        without_query(url),
        "https://releases.nixos.org/nixos/unstable/nixos-26.11pre1.c593/nixexprs.tar.zst"
    );
    assert_eq!(without_query("https://x.example/a"), "https://x.example/a");
    assert_eq!(query_param(url, "lastModified").as_deref(), Some("17"));
    assert_eq!(query_param(url, "missing"), None);
    assert_eq!(query_param("https://x.example/a", "rev"), None);
    assert_eq!(query_param("https://x.example/a?revision=1", "rev"), None);
    assert_eq!(release_name("nixexprs.tar.zst"), "nixexprs.tar.zst");
}

#[test]
fn only_a_full_commit_hash_is_a_revision() {
    let sha256 = "a".repeat(64);
    let listed = |rev: &str| format!("{rev}\trefs/heads/main\n");

    for rev in [
        "",
        "abc",
        "not-a-hash-at-all",
        &"g".repeat(40),
        &"a".repeat(41),
    ] {
        assert_eq!(pick_rev(&listed(rev), Some("main")), None, "{rev:?}");
    }

    assert_eq!(
        pick_rev(&listed(&sha256), Some("main")).as_deref(),
        Some(sha256.as_str())
    );
    assert_eq!(
        ls_remote_rev(&captured(true, &listed(""), ""), Some("main"))
            .map_err(|error| error.to_string()),
        Err("main not found upstream".to_owned())
    );
}

fn percent_encode(text: &str, plain: Plain) -> String {
    text.chars().fold(String::new(), |mut out, ch| {
        if matches!(plain, Plain::Keep) && ch.is_ascii_alphanumeric() {
            out.push(ch);
        } else {
            for byte in ch.to_string().bytes() {
                out.push('%');
                for nibble in [byte >> 4_u8, byte & 0xF_u8] {
                    out.extend(
                        char::from_digit(u32::from(nibble), 16)
                            .map(|digit| digit.to_ascii_uppercase()),
                    );
                }
            }
        }

        out
    })
}

#[test]
fn percent_decode_reads_back_every_encoded_byte() {
    let texts = ["", "a b", "100%", "a+b=c&d", "ü/é?#", "%zz", "\u{1f980}"];

    for text in texts {
        let all = percent_encode(text, Plain::Encode);
        let encoded = [all.to_lowercase(), all, percent_encode(text, Plain::Keep)];

        for each in encoded {
            assert_eq!(percent_decode(&each), text, "{each}");
        }
    }

    assert_eq!(percent_decode("a+b"), "a+b");
    assert_eq!(percent_decode("x%A"), "x%A");
    assert_eq!(percent_decode("%+5"), "%+5");
    assert_eq!(percent_decode("%5"), "%5");
}
