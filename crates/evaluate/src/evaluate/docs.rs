use std::fs;

use drakeflake_flake::{FlakeError, OnSkip, SystemKind};

use super::{EvalContext, evaluate_skipping};
use crate::cache::OPTIONS_SKIP_FILE;
use crate::error::EvaluateError;
use crate::skipped::Skipped;

pub(super) fn options_text(
    context: EvalContext<'_>,
    on_fallback: impl FnOnce(),
    on_skip: OnSkip<'_>,
) -> (Result<String, EvaluateError>, Vec<Skipped>) {
    let EvalContext {
        nix,
        target,
        cache: _,
    } = context;

    // Home Manager builds its manual only as a package of the home.
    if target.kind == SystemKind::Home {
        let (text, skipped) = evaluate_docs(context, on_skip);
        return (text.map_err(EvaluateError::from), skipped);
    }

    match drakeflake_flake::build_options_json(nix, target) {
        Ok(path) => (
            fs::read_to_string(&path).map_err(|source| EvaluateError::Read { path, source }),
            Vec::new(),
        ),
        Err(build_error) => {
            log::warn!("cannot build options.json, evaluating instead: {build_error}");
            on_fallback();

            let (text, skipped) = evaluate_docs(context, on_skip);

            (
                text.map_err(|eval| EvaluateError::Fallback {
                    build: Box::new(build_error),
                    eval: Box::new(eval),
                }),
                skipped,
            )
        }
    }
}

fn evaluate_docs(
    EvalContext { nix, target, cache }: EvalContext<'_>,
    on_skip: OnSkip<'_>,
) -> (Result<String, FlakeError>, Vec<Skipped>) {
    let tree = target.kind.into();

    evaluate_skipping(
        cache,
        OPTIONS_SKIP_FILE,
        |skips| drakeflake_flake::eval_options_doc(nix, target, &tree, skips),
        on_skip,
    )
}
