use drakeflake_plan::SyntaxError;

use super::FileError;

#[test]
fn a_syntax_error_names_the_file_and_leaves_out_warnings() {
    let error = FileError::Syntax {
        file: "flake.nix".to_owned(),
        error: SyntaxError::Invalid(
            "warning: unknown setting 'lazy-trees'\nerror: undefined variable 'nixpkgs'\n  at 5"
                .to_owned(),
        ),
    };

    assert_eq!(
        error.to_string(),
        "flake.nix would no longer be valid Nix:\nerror: undefined variable 'nixpkgs'\n  at 5"
    );
}
