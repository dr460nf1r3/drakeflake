use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;

#[derive(Clone, Copy)]
enum Plain {
    Keep,
    Encode,
}

/// What a remote that lists `output` answers.
fn latest(output: &str, reference: Option<&str>) -> Result<String, String> {
    let (_runner, exec) = ScriptedRunner::answering(vec![Ok(success(output))]);
    remote_rev(&exec, "https://example.org/r.git", reference).map_err(|error| error.to_string())
}

#[test]
fn an_http_error_fails_the_tarball_check() {
    let message = "curl: (22) The requested URL returned error: 404";
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(failure(message))]);

    let error = immutable_link(&exec, "https://example.org/alpha.tar.gz").unwrap_err();

    assert!(error.to_string().contains(message), "{error}");
    assert!(runner.calls()[0].has_arg("--fail"));
    assert_eq!(runner.calls()[0].arg_after("--proto"), Some("=https,http"));
}

#[test]
fn refs_are_matched_branch_tag_then_literal() {
    let revs = ["1", "2", "3", "4", "5", "6"].map(|digit| digit.repeat(40));
    let [branch, tag, peeled, head, pull, shadowed] = &revs;

    let output = format!(
        "{shadowed}\trefs/tags/main\n{branch}\trefs/heads/main\n{tag}\trefs/tags/v1\n{peeled}\trefs/tags/v1^{{}}\n{tag}\trefs/tags/v2\n{head}\tHEAD\n{pull}\trefs/pull/1/head\nnot a ref line\n"
    );

    for (reference, expected) in [
        (Some("main"), branch),
        (Some("v1"), peeled),
        (Some("v2"), tag),
        (Some("refs/pull/1/head"), pull),
        (None, head),
    ] {
        assert_eq!(latest(&output, reference).as_ref(), Ok(expected));
    }
}

#[test]
fn an_unlisted_ref_has_no_revision() {
    let others = "5555555555555555555555555555555555555555\trefs/remotes/origin/main\n6666666666666666666666666666666666666666\trefs/remotes/fork/main\n";

    for (output, reference, expected) in [
        (others, Some("main"), "main not found upstream"),
        (
            "garbage without tabs\n",
            Some("main"),
            "main not found upstream",
        ),
        ("", None, "HEAD not found upstream"),
    ] {
        assert_eq!(latest(output, reference), Err(expected.to_owned()));
    }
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
    let listed = |rev: &str| latest(&format!("{rev}\trefs/heads/main\n"), Some("main"));

    for rev in [
        "",
        "abc",
        "not-a-hash-at-all",
        &"g".repeat(40),
        &"a".repeat(41),
    ] {
        assert!(listed(rev).is_err(), "{rev:?}");
    }

    assert_eq!(listed(&sha256), Ok(sha256));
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
