use drakeflake_exec::Captured;
use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

const TEXT: &str = "{\n  a = \"äöü\"; pkgs = pkgs;\n}\n";

fn files() -> Vec<SourceFile> {
    ["a.nix", "sub/b.nix"]
        .map(|name| SourceFile {
            name: name.to_owned(),
            text: TEXT.to_owned(),
        })
        .to_vec()
}

fn run(tool: Tool, answer: &'static str) -> Result<Vec<Finding>, CheckupError> {
    let (_runner, exec) = ScriptedRunner::start(move |_| Ok(success(answer)));
    run_tool(&exec, tool, Path::new("/flake"), &files())
}

#[test]
fn a_suggestion_of_statix_replaces_the_bytes_it_names() {
    let found = run(
        Tool::Statix,
        r#"{"file":"./skipped.nix","report":[{"code":3,"diagnostics":[]}]}
{"file":"./a.nix","report":[
  {"code":0,"diagnostics":[{"at":{"from":{"line":1,"column":1},"to":{"line":1,"column":2}},"message":"syntax","suggestion":null}]},
  {"code":3,"diagnostics":[{"at":{"from":{"line":2,"column":17},"to":{"line":2,"column":29}},"message":"write `inherit`",
    "suggestion":{"at":{"from":{"line":2,"column":17},"to":{"line":2,"column":29}},"fix":"inherit pkgs;"}}]}]}"#,
    )
    .unwrap();

    let start = TEXT.find("pkgs = ").unwrap();

    assert_eq!(
        found,
        [Finding {
            kind: Kind::Lint,
            file: "a.nix".to_owned(),
            site: Site {
                line: 2,
                column: 17
            },
            text: "write `inherit`".to_owned(),
            fix: Some(Fix::Replace(Replacement {
                range: start..start + 12,
                old: "pkgs = pkgs;".to_owned(),
                new: "inherit pkgs;".to_owned(),
            })),
        }]
    );
}

#[test]
fn a_lint_about_several_places_is_one_finding() {
    let found = run(
        Tool::Statix,
        r#"{"file":"./a.nix","report":[{"code":20,"note":"Avoid repeated keys in attribute sets","diagnostics":[
    {"at":{"from":{"line":2,"column":3},"to":{"line":2,"column":4}},"message":"The key `a` is first assigned here ...","suggestion":null},
    {"at":{"from":{"line":2,"column":15},"to":{"line":2,"column":19}},"message":"... repeated here ...","suggestion":null}]}]}"#,
    )
    .unwrap();

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].text, "Avoid repeated keys in attribute sets");
    assert_eq!(found[0].site, Site { line: 2, column: 3 });
}

#[test]
fn deadnix_answers_with_one_line_per_file() {
    let found = run(
        Tool::Deadnix,
        "{\"file\":\"sub/b.nix\",\"results\":[{\"column\":6,\"endColumn\":7,\"line\":1,\"message\":\"Unused lambda pattern: y\"}]}\n{\"file\":\"a.nix\",\"results\":[{\"message\":\"unexpected end of file\"}]}\n",
    )
    .unwrap();

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].file, "sub/b.nix");
    assert_eq!(found[0].fix, Some(Fix::DeadCode));
}

#[test]
fn an_answer_that_is_no_json_is_an_error() {
    run(Tool::Statix, "no json").unwrap_err();
}

#[test]
fn settings_statix_cannot_read_are_an_error() {
    let (_runner, exec) = ScriptedRunner::start(|_| {
        Ok(Captured::new(
            Some(0_i32),
            Vec::new(),
            "config error: unable to parse config file\n  |\nunclosed array\n".to_owned(),
        ))
    });

    let error = run_tool(&exec, Tool::Statix, Path::new("/flake"), &files()).unwrap_err();

    assert_eq!(
        error.to_string(),
        "statix: config error: unable to parse config file"
    );
    assert_eq!(run(Tool::Statix, "").unwrap(), []);
}
