# Evaluation, generated files and inputs

## Running programs

- Anything that starts a program takes a `drakeflake_exec::Context`. Anything
  that evaluates takes `&drakeflake_flake::Nix`. Pass them as parameters, never
  store them in `Target`. Threads get a clone (`Nix::sibling`, `Nix::workers`).
- Pty and detached programs (`hub/pty*`, `hub/terminal`) are outside the port.
- A new load cancels the previous one. Each operation has its own cancel token.
- Test `is_cancelled()` and `is_timeout()` on errors. Never search program
  output to detect a cancel or a timeout. The few stderr matches
  (`missing_attribute`, `failing_attribute`, `is_missing_output`) match exact
  Nix wording.
- Sharded evaluations share one slot pool, sized by CPU and half the free memory.
- Never reload fully when only the output path changes (`Hub::set_managed`).

## Tests

- Enable `drakeflake-exec`'s `testing` feature. Use `ScriptedRunner` and read
  `runner.calls()`. Hub tests use `Hub::with_context`.

## Load and reload

- The load pipeline (`hub/steps.rs`) runs in parallel with priorities.
- Values are evaluated only for options in `USER_FILES`. The rest show defaults
  and evaluate on demand.
- After Apply, only changed options re-evaluate (`hub/reload.rs`).
- A changed fingerprint renames the skip lists of values to `*-skip-old.json`.
  Their names are left out of the walk and then tried one by one
  (`crates/flake/src/recheck.rs`). Other skip lists are removed.
- A page that needs one expression caches its answer with
  `drakeflake_evaluate`'s `cached_or`, keyed by the fingerprint.
- Reloading the same flake and host keeps staged changes. Switching systems
  drops them.
- A save that creates the git repository restarts the load, because Nix refused
  untracked files until then.
- Pass a flake reference from the user or the config through `normalize_flake`.
  It turns `path:` inside a git repository into the plain folder, since `path:`
  copies ignored files to the store. It also writes out `~/`, which Nix does not
  know.
- The store copy of a flake in a git repository holds the whole repository. Map
  its paths with `source_file` and `source_prefix`, never by joining them to the
  flake folder.

## Generated files

Code is in `crates/file/src/{module,option}.rs`.

- Shared prefixes become nested attribute sets.
- Per-host scope is `lib.mkIf (config.networking.hostName == …)`, never on
  hostName itself.
- In an output folder a split layout writes `default.nix`, a single file
  `drakeflake.nix`. Read the state with `Session::load_managed`, which carries it
  over from the other entry before the first save. That save backs the other
  entry up and removes it, unless it belongs to another saved target.
- Stale and superseded parts come from the entry's `# drakeflake-files:` list.
  Without a list, only a dedicated parts folder is searched
  (`rendered/stale.rs`), never the folder of a `default.nix` entry, which may be
  the flake root. That search skips symlinks and any folder holding another
  entry.
- Source questions use the syntax tree (`drakeflake_validate::definition_sites`,
  `drakeflake_file::is_imported`), never text search.
- `is_imported` misses `modules` lists and loaders. Ask `hub/import.rs`, which
  evaluates, before telling the user that a file is not imported.

## Inputs and setup

- The first start without a flake runs the setup assistant. `DRAKEFLAKE_SETUP=1`
  forces it.
- `nix flake update` exits 0 when GitHub rate-limits and keeps cached revisions.
  `UpdatePlan` therefore pins known-newest inputs with `--override-input`.

## Hub ownership

- `Session` holds loaded state under one lock. Readers take `snapshot()`. Never
  add a second `Mutex` for state that changes with it.
- `Hub::spawn_background` reads. Writing files, pty programs and commits are
  `Exclusive` methods, reachable only through `Hub::spawn_exclusive`.
- A second operation gets `HubError::Busy`.
- `Running(true)` and `Finished` post under the slot lock, so a new start never
  overtakes the old end.
