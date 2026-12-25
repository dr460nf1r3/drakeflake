mod docs;

use core::str::FromStr as _;
use std::time::Instant;

use docs::options_text;
use drakeflake_flake::{FlakeError, Nix, OnSkip, OptionSource, Packages, Skips, SkipsOf, Target};
use drakeflake_store::{OptionIndex, PackageIndex, ParseError, ValueSnapshot, validate_object};

use crate::cache::{
    Cache, PACKAGES_SKIP_FILE, Refresh, RefreshError, VALUES_SKIP_FILE, Wait, old_skip_file,
    tree_file,
};
use crate::error::EvaluateError;
use crate::fresh::Fresh;
use crate::skipped::Skipped;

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
    pub result: Result<T, EvaluateError>,
    pub skipped: Vec<Skipped>,
}

#[derive(Debug)]
pub struct IndexedPackages<T = PackageIndex> {
    pub index: Fresh<T>,
    /// Attributes that hold more packages.
    pub sets: Vec<String>,
}

#[must_use = "an incomplete run must be reported"]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refreshed {
    Complete,
    Incomplete,
    /// Another evaluation holds the cache, and it evaluates the same flake.
    Busy,
}

impl<T> Evaluated<Fresh<T>> {
    fn parsed<F>(
        (text, skipped): (Result<String, F>, Vec<Skipped>),
        parse: impl FnOnce(&str) -> Result<T, ParseError>,
    ) -> Self
    where
        F: Into<EvaluateError>,
    {
        Self {
            result: text
                .map_err(Into::into)
                .and_then(|text| Fresh::read(text, parse).map_err(EvaluateError::Parse)),
            skipped,
        }
    }
}

fn evaluate_skipping<T>(
    cache: &Cache,
    file: &str,
    evaluate: impl FnOnce(&mut Skips<'_>) -> T,
    on_skip: OnSkip<'_>,
) -> (T, Vec<Skipped>) {
    let mut skips = Skips::new(cache.read_list(file), on_skip);
    let result = evaluate(&mut skips);

    // A lost skip list only makes the next run find the broken entries again.
    cache.write_list(file, &skips.list).ok();

    (result, skipped(&skips))
}

/// A skip list of an older flake keeps its own file until every name in it was tried again.
pub fn values_text(
    context: EvalContext<'_>,
    tree: &OptionSource,
    on_skip: OnSkip<'_>,
) -> (Result<String, FlakeError>, Vec<Skipped>) {
    let file = &tree_file(tree, VALUES_SKIP_FILE);
    let EvalContext { nix, target, cache } = context;
    let old_file = old_skip_file(file);

    let (source, made_from) = if cache.contains(&old_file) {
        (&old_file, SkipsOf::AnOlderFlake)
    } else {
        (file, SkipsOf::ThisFlake)
    };

    let mut skips = Skips::new(cache.read_list(source), on_skip);
    let result = drakeflake_flake::snapshot_values(nix, target, tree, &mut skips, made_from);

    let checked = result.is_ok();
    let kept = cache.write_list(if checked { file } else { source }, &skips.list);

    if checked && kept.is_ok() && made_from == SkipsOf::AnOlderFlake {
        cache.remove(&old_file).ok();
    }

    (result, skipped(&skips))
}

fn skipped(skips: &Skips<'_>) -> Vec<Skipped> {
    skips
        .list
        .iter()
        .map(|entry| Skipped::from(entry.as_str()))
        .collect()
}

/// `on_fallback` runs when the manual of the system does not build and its options are evaluated.
pub fn option_index(
    context: EvalContext<'_>,
    tree: &OptionSource,
    on_fallback: impl FnOnce(),
    on_skip: OnSkip<'_>,
) -> Evaluated<Fresh<OptionIndex>> {
    Evaluated::parsed(
        options_text(context, tree, on_fallback, on_skip),
        OptionIndex::from_str,
    )
}

pub fn option_values(
    context: EvalContext<'_>,
    tree: &OptionSource,
    on_skip: OnSkip<'_>,
) -> Evaluated<Fresh<ValueSnapshot>> {
    Evaluated::parsed(values_text(context, tree, on_skip), ValueSnapshot::from_str)
}

pub fn package_index(context: EvalContext<'_>, on_skip: OnSkip<'_>) -> Evaluated<IndexedPackages> {
    indexed_packages(context, on_skip, PackageIndex::from_str)
}

/// Only the attributes that hold more packages, without the index.
pub fn package_sets(
    EvalContext { nix, target, cache }: EvalContext<'_>,
) -> Result<Vec<String>, FlakeError> {
    let mut skips = Skips::quiet(cache.read_list(PACKAGES_SKIP_FILE));

    drakeflake_flake::package_sets(nix, target, &mut skips)
}

fn indexed_packages<T>(
    context: EvalContext<'_>,
    on_skip: OnSkip<'_>,
    parse: impl FnOnce(&str) -> Result<T, ParseError>,
) -> Evaluated<IndexedPackages<T>> {
    let EvalContext { nix, target, cache } = context;

    let (packages, skipped) = evaluate_skipping(
        cache,
        PACKAGES_SKIP_FILE,
        |skips| drakeflake_flake::package_index(nix, target, skips),
        on_skip,
    );

    let result = packages
        .map_err(EvaluateError::from)
        .and_then(|Packages { index, sets }| {
            let index = Fresh::read(index, parse).map_err(EvaluateError::Parse)?;
            Ok(IndexedPackages { index, sets })
        });

    Evaluated { result, skipped }
}

/// Losing the older names only hides which options are new.
pub fn keep_names_before_update(refresh: &Refresh<'_>, target: &Target) {
    refresh
        .keep_names_before_update(target)
        .unwrap_or_else(|error| log::warn!("cannot keep the older option names: {error}"));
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

    keep_names_before_update(&refresh, target);

    let mut complete = refresh
        .forget_skips_unless(Some(fingerprint))
        .inspect_err(|error| log::warn!("cannot forget the old skip lists: {error}"))
        .is_ok();

    complete &= refresh
        .forget_home()
        .inspect_err(|error| log::warn!("cannot forget the old Home Manager data: {error}"))
        .is_ok();

    let context = EvalContext {
        nix,
        target,
        cache: &cache,
    };

    complete &= save_options(context, index_key, progress);
    complete &= save_installed(context);
    complete &= save_values(context, progress);
    complete &= save_packages(context, fingerprint, progress);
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

fn save<T>(what: &str, evaluated: Evaluated<T>, store: impl FnOnce(T) -> bool) -> bool {
    match evaluated.result {
        Ok(answer) => {
            log::debug!("{what} evaluated ({} skipped)", evaluated.skipped.len());
            store(answer)
        }
        Err(error) => {
            log::warn!("{what} failed: {error}");
            false
        }
    }
}

fn save_options(context: EvalContext<'_>, index_key: Option<&str>, progress: Progress<'_>) -> bool {
    let cache = context.cache;
    let tree = context.target.kind.into();

    if cache.options_current(&tree, index_key) {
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
            &tree,
            || progress("Evaluating option documentation…"),
            &on_skip,
        ),
        |text| validate_object(text, "options.json"),
    );

    save("option index", evaluated, |index| {
        cache.store_options(&tree, &index, index_key).saved
    })
}

fn save_installed(context: EvalContext<'_>) -> bool {
    match drakeflake_flake::installed_packages(context.nix, context.target) {
        Ok(names) => context.cache.store_installed(&names),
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

    let tree = context.target.kind.into();
    let evaluated = Evaluated::parsed(values_text(context, &tree, &on_skip), |text| {
        validate_object(text, "value snapshot")
    });

    save("option values", evaluated, |values| {
        context.cache.store_values(&tree, &values)
    })
}

fn save_packages(context: EvalContext<'_>, fingerprint: &str, progress: Progress<'_>) -> bool {
    let cache = context.cache;

    progress("Indexing packages…");
    let on_skip = |_: &str, count: usize| {
        progress(&format!("Indexing packages (skipping {count} broken)"));
    };

    let evaluated = indexed_packages(context, &on_skip, |text| {
        validate_object(text, "package index")
    });

    save(
        "package index",
        evaluated,
        |IndexedPackages { index, sets }| {
            cache.store_package_sets(fingerprint, &sets);
            cache.store_packages(&index).saved
        },
    )
}

#[cfg(test)]
mod tests;
