use drakeflake_exec::Captured;
use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};

use super::*;

const URL: &str = "https://example.org/[1-9]";
const SECRET: &str = "gho_testtoken0123456789";

fn request(url: &str) -> Request<'_> {
    Request::new(url, Duration::from_secs(30), 100)
}

fn sent(send: impl FnOnce(&Context) -> Result<Answer, RequestError>) -> (Call, Answer) {
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success("text\n200"))]);
    let answer = send(&exec).unwrap();
    (runner.calls().remove(0), answer)
}

fn refused(answer: Captured) -> RequestError {
    let (_runner, exec) = ScriptedRunner::answering(vec![Ok(answer)]);
    request(URL).get(&exec).unwrap_err()
}

#[test]
fn every_kind_of_request_is_hardened() {
    let file = Path::new("/tmp/file");
    let (runner, exec) = ScriptedRunner::start(|_| Ok(success("")));
    statuses(&exec, &[URL.to_owned()]).unwrap_err();

    let calls = [
        sent(|sender| request(URL).get(sender)).0,
        sent(|sender| request(URL).head(sender)).0,
        sent(|sender| request(URL).save(sender, file)).0,
        runner.calls().remove(0),
    ];

    for call in &calls {
        assert_eq!(call.program, "curl");
        assert_eq!(call.args[0], "-q");
        assert_eq!(call.arg_after("--proto"), Some("=https"));
        assert_eq!(call.arg_after("--max-time"), Some("30"));
        assert!(call.has_arg("--globoff"));
        assert!(!call.has_arg("--location"));
        assert_eq!(call.args.last().unwrap(), URL);
    }

    assert_eq!(calls[0].arg_after("--"), Some(URL));
    assert_eq!(calls[0].arg_after("--max-filesize"), Some("100"));
    assert_eq!(calls[0].timeout, Duration::from_secs(40));
    assert!(calls[1].has_arg("-I"));
    assert_eq!(calls[2].arg_after("-o"), Some("/tmp/file"));
}

#[test]
fn redirects_and_http_are_only_used_when_asked_for() {
    let (call, _) = sent(|exec| request(URL).follow().allow_http().get(exec));

    assert!(call.has_arg("--location"));
    assert!(call.has_arg("--fail"));
    assert_eq!(call.arg_after("--proto"), Some("=https,http"));
}

#[test]
fn the_token_only_travels_on_standard_input() {
    let token = Token::new(SECRET);
    let (call, _) = sent(|exec| request(URL).token(token.as_ref()).get(exec));

    assert_eq!(call.arg_after("--config"), Some("-"));
    assert_eq!(
        call.input.as_deref(),
        Some("header = \"Authorization: Bearer gho_testtoken0123456789\"\n")
    );
    assert!(!format!("{:?} {token:?}", call.args).contains(SECRET));

    let (anonymous, _) = sent(|exec| request(URL).get(exec));
    assert!(!anonymous.has_arg("--config"));
    assert_eq!(anonymous.input, None);
}

#[test]
fn a_token_cannot_add_curl_options() {
    for text in ["", "a\"\noutput = \"/tmp/x", "a b", "ä"] {
        assert_eq!(Token::new(text), None, "{text:?}");
    }
}

#[test]
fn the_status_and_the_details_follow_the_body() {
    let ask = |output: &str| {
        let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(output))]);
        let answer = request(URL)
            .details(&[Detail::Seconds, Detail::Header("etag")])
            .get(&exec);

        assert_eq!(
            runner.calls()[0].arg_after("-w"),
            Some("\n%{http_code} %{time_total} %header{etag}")
        );
        answer
    };

    let full = ask("one\ntwo\n\n404 0.5 W/\"a\"").unwrap();
    assert_eq!((full.status, full.body.as_str()), (404, "one\ntwo\n"));
    assert_eq!(full.details, ["0.5", "W/\"a\""]);

    let bare = ask("200 0.5 ").unwrap();
    assert_eq!((bare.status, bare.body.as_str()), (200, ""));
    assert_eq!(bare.details, ["0.5", ""]);

    assert!(matches!(ask("nonsense"), Err(RequestError::Failed(_))));
}

#[test]
fn a_failure_holds_the_last_line_of_curl() {
    let line = "curl: (6) Could not resolve host: example.org";

    assert!(matches!(
        refused(failure(&format!("Warning: retry\n{line}\n"))),
        RequestError::Failed(found) if found == line
    ));
    assert_eq!(refused(failure("")).to_string(), "no details");
}

#[test]
fn an_answer_over_the_limit_is_told_apart() {
    let stopped = Captured::new(Some(63_i32), Vec::new(), "curl: (63) too large".to_owned());
    assert!(matches!(refused(stopped), RequestError::TooLarge(_)));

    let (_runner, exec) = ScriptedRunner::start(|call| {
        Err(ExecError::OutputTooLarge {
            program: call.program.to_string_lossy().into_owned(),
            limit: 100,
        })
    });

    assert!(matches!(
        request(URL).get(&exec),
        Err(RequestError::TooLarge(_))
    ));
}

#[test]
fn an_answer_that_is_no_utf8_is_marked() {
    let output = Captured::new(Some(0_i32), b"\xff\n200".to_vec(), String::new());
    let (_runner, exec) = ScriptedRunner::answering(vec![Ok(output)]);

    assert!(!request(URL).get(&exec).unwrap().is_utf8);
    assert!(sent(|sender| request(URL).get(sender)).1.is_utf8);
}

#[test]
fn statuses_come_in_the_order_of_the_addresses() {
    let urls = ["a", "b", "c"].map(|name| format!("https://example.org/{name}"));
    let ask = |answer: Captured| {
        let (_runner, exec) = ScriptedRunner::answering(vec![Ok(answer)]);
        statuses(&exec, &urls)
    };

    assert_eq!(
        ask(success("2 404\n0 200\n1 000\n9 200\n")).unwrap(),
        [Some(200), None, Some(404)]
    );
    assert!(matches!(
        ask(failure("curl: (6) Could not resolve host\n")),
        Err(RequestError::Failed(line)) if line == "curl: (6) Could not resolve host"
    ));
}
