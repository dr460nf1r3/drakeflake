use core::str::FromStr as _;
use std::fs;
use std::time::Instant;

use drakeflake_flake::{FlakeError, Nix, OnSkip, OptionSource, Skips, Target};
use drakeflake_store::{OptionIndex, PackageIndex, ParseError, ValueSnapshot, validate_object};

use crate::cache::{
    Cache, OPTIONS_SKIP_FILE, PACKAGES_FILE, PACKAGES_SKIP_FILE, Refresh, RefreshError,
    VALUES_FILE, VALUES_SKIP_FILE, Wait,
};
use crate::error::EvaluateError;
use crate::skipped::Skipped;
use crate::store::{options_reusable, store_installed, store_option_index};

pub type Progress<'a> = &'a (dyn Fn(&str) + Sync);

#[derive(Debug, Clone, Copy)]
pub struct EvalContext<'a> {
    pub nix: &'a Nix,
    pub target: &'a Target,
    pub cache: &'a Cache,
}

#[derive(Debug)]
#[must_use = "a dropped evaluation was run for nothing"]
pub struct Evaluated<T> {
    pub result: Result<(String, T), EvaluateError>,
    pub skipped: Vec<Skipped>,
}

#[must_use = "an incomplete run must be reported"]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refreshed {
    Complete,
    Incomplete,
    /// Another evaluation holds the cache, and it evaluates the same flake.
    Busy,
}

impl<T> Evaluated<T> {
    fn parsed<F>(
        (text, skipped): (Result<String, F>, Vec<Skipped>),
        parse: impl FnOnce(&str) -> Result<T, ParseError>,
    ) -> Self
    where
        F: Into<EvaluateError>,
    {
        Self {
            result: parse_json(text, parse),
            skipped,
        }
    }
}

#[must_use = "the evaluation's result is the reason to run it"]
pub fn evaluate_skipping<T>(
    cache: &Cache,
    file: &str,
    evaluate: impl FnOnce(&mut Skips<'_>) -> T,
    on_skip: OnSkip<'_>,
) -> (T, Vec<Skipped>) {
    let mut skips = Skips::new(cache.read_list(file), on_skip);
    let result = evaluate(&mut skips);

    // A lost skip list only makes the next run find the broken entries again.
    cache.write_list(file, &skips.list).ok();
    let skipped = skips
        .list
        .iter()
        .map(|entry| Skipped::from(entry.as_str()))
        .collect();

    (result, skipped)
}

pub fn parse_json<T, F>(
    text: Result<String, F>,
    parse: impl FnOnce(&str) -> Result<T, ParseError>,
) -> Result<(String, T), EvaluateError>
where
    F: Into<EvaluateError>,
{
    let text = text.map_err(Into::into)?;
    let parsed = parse(&text).map_err(EvaluateError::Parse)?;
    Ok((text, parsed))
}

pub fn option_index(
    context: EvalContext<'_>,
    on_fallback: impl FnOnce(),
    on_skip: OnSkip<'_>,
) -> Evaluated<OptionIndex> {
    Evaluated::parsed(
        options_text(context, on_fallback, on_skip),
        OptionIndex::from_str,
    )
}

pub fn option_values(context: EvalContext<'_>, on_skip: OnSkip<'_>) -> Evaluated<ValueSnapshot> {
    Evaluated::parsed(values_text(context, on_skip), ValueSnapshot::from_str)
}

pub fn package_index(context: EvalContext<'_>, on_skip: OnSkip<'_>) -> Evaluated<PackageIndex> {
    Evaluated::parsed(packages_text(context, on_skip), PackageIndex::from_str)
}

fn options_text(
    context: EvalContext<'_>,
    on_fallback: impl FnOnce(),
    on_skip: OnSkip<'_>,
) -> (Result<String, EvaluateError>, Vec<Skipped>) {
    let EvalContext { nix, target, cache } = context;

    match drakeflake_flake::build_options_json(nix, target) {
        Ok(path) => (
            fs::read_to_string(&path).map_err(|source| EvaluateError::Read { path, source }),
            Vec::new(),
        ),
        Err(build_error) => {
            log::warn!("cannot build options.json, evaluating instead: {build_error}");
            on_fallback();

            let (text, skipped) = evaluate_skipping(
                cache,
                OPTIONS_SKIP_FILE,
                |skips| {
                    drakeflake_flake::eval_options_doc(nix, target, &OptionSource::System, skips)
                },
                on_skip,
            );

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

fn values_text(
    context: EvalContext<'_>,
    on_skip: OnSkip<'_>,
) -> (Result<String, FlakeError>, Vec<Skipped>) {
    let EvalContext { nix, target, cache } = context;

    evaluate_skipping(
        cache,
        VALUES_SKIP_FILE,
        |skips| drakeflake_flake::snapshot_values(nix, target, &OptionSource::System, skips),
        on_skip,
    )
}

fn packages_text(
    context: EvalContext<'_>,
    on_skip: OnSkip<'_>,
) -> (Result<String, FlakeError>, Vec<Skipped>) {
    let EvalContext { nix, target, cache } = context;

    evaluate_skipping(
        cache,
        PACKAGES_SKIP_FILE,
        |skips| drakeflake_flake::package_index(nix, target, skips),
        on_skip,
    )
}

/// The fingerprint is saved only after a complete run, so a partial one is evaluated again.
pub fn refresh(
    nix: &Nix,
    target: &Target,
    fingerprint: &str,
    index_key: Option<&str>,
    progress: Progress<'_>,
) -> Refreshed {
    let started = Instant::now();
    let cache = Cache::for_target(target);

    let refresh = match cache.begin_refresh(Wait::No) {
        Ok(refresh) => refresh,
        Err(RefreshError::Busy) => return Refreshed::Busy,
        Err(error) => {
            log::warn!("{error}");
            return Refreshed::Incomplete;
        }
    };

    if refresh.previous() == Some(fingerprint) {
        log::debug!("another evaluation refreshed the cache meanwhile");
        return committed(refresh, fingerprint);
    }

    let mut complete = refresh
        .forget_skips_unless(Some(fingerprint))
        .inspect_err(|error| log::warn!("cannot forget the old skip lists: {error}"))
        .is_ok();

    complete &= refresh
        .forget_home_values()
        .inspect_err(|error| log::warn!("cannot forget the old Home Manager values: {error}"))
        .is_ok();

    let context = EvalContext {
        nix,
        target,
        cache: &cache,
    };

    complete &= save_options(context, index_key, progress);
    complete &= save_installed(context);
    complete &= save_values(context, progress);
    complete &= save_packages(context, progress);
    complete &= crate::persistence::persistence_for(nix, target, &cache, fingerprint)
        .inspect_err(|error| log::warn!("persisted entries failed: {error}"))
        .is_ok();

    log::info!(
        "evaluation of {} finished in {:.1?} (complete {complete})",
        target.host,
        started.elapsed()
    );

    if complete {
        committed(refresh, fingerprint)
    } else {
        Refreshed::Incomplete
    }
}

fn committed(refresh: Refresh<'_>, fingerprint: &str) -> Refreshed {
    match refresh.commit(fingerprint) {
        Ok(()) => Refreshed::Complete,
        Err(error) => {
            log::warn!("cannot save the configuration fingerprint: {error}");
            Refreshed::Incomplete
        }
    }
}

fn save<T>(what: &str, evaluated: Evaluated<T>, store: impl FnOnce(&str) -> bool) -> bool {
    match evaluated.result {
        Ok((text, _)) => {
            log::debug!("{what} evaluated ({} skipped)", evaluated.skipped.len());
            store(&text)
        }
        Err(error) => {
            log::warn!("{what} failed: {error}");
            false
        }
    }
}

fn save_options(context: EvalContext<'_>, index_key: Option<&str>, progress: Progress<'_>) -> bool {
    let cache = context.cache;

    if options_reusable(cache, index_key) {
        log::debug!("option declarations unchanged, keeping the cached option index");
        return true;
    }

    progress("Building the option index…");
    let on_skip = |_: &str, count: usize| {
        progress(&format!(
            "Evaluating option documentation (skipping {count} broken)"
        ));
    };

    let evaluated = Evaluated::parsed(
        options_text(
            context,
            || progress("Evaluating option documentation…"),
            &on_skip,
        ),
        |text| validate_object(text, "options.json"),
    );

    save("option index", evaluated, |text| {
        store_option_index(cache, text, index_key)
    })
}

fn save_installed(context: EvalContext<'_>) -> bool {
    match drakeflake_flake::installed_packages(context.nix, context.target) {
        Ok(names) => store_installed(context.cache, &names),
        Err(error) => {
            log::warn!("could not read installed packages: {error}");
            false
        }
    }
}

fn save_values(context: EvalContext<'_>, progress: Progress<'_>) -> bool {
    progress("Evaluating current option values…");
    let on_skip = |_: &str, count: usize| {
        progress(&format!(
            "Evaluating current option values (skipping {count} that fail)"
        ));
    };

    let evaluated = Evaluated::parsed(values_text(context, &on_skip), |text| {
        validate_object(text, "value snapshot")
    });

    save("option values", evaluated, |text| {
        context.cache.write(VALUES_FILE, text).is_ok()
    })
}

fn save_packages(context: EvalContext<'_>, progress: Progress<'_>) -> bool {
    progress("Indexing packages…");
    let on_skip = |_: &str, count: usize| {
        progress(&format!("Indexing packages (skipping {count} broken)"));
    };

    let evaluated = Evaluated::parsed(packages_text(context, &on_skip), |text| {
        validate_object(text, "package index")
    });

    save("package index", evaluated, |text| {
        context.cache.write(PACKAGES_FILE, text).is_ok()
    })
}

#[cfg(test)]
mod tests;
