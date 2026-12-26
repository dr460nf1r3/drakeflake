# Evaluation, generated files and inputs

## Running programs

- Anything that starts a program takes a `drakeflake_exec::Context`. Anything
  that evaluates takes `&drakeflake_flake::Nix`. Pass them as parameters, never
  store them in `Target`. Threads get a clone (`Nix::sibling`, `Nix::workers`).
- `crates/request` makes every request to the network. `Request` owns the flags
  of curl, the limits, the status and the error line. `references` and `fetch`
  own the environment of git, which keeps the ssh command of the user. Never
  build a curl call or a `git ls-remote` elsewhere. A pull or fetch the user
  starts runs in the pty instead, where git may ask.
- `crates/git` asks the local repository: `Repository::at(exec, dir)` and
  `file_state`. It never writes. `hub/commit/repo.rs` and `git_track` do.
- Pty and detached programs (`hub/pty*`, `hub/terminal`) are outside the port.
- A new load cancels the previous one. Each operation has its own cancel token.
- Test `is_cancelled()` and `is_timeout()` on errors. Never search program
  output to detect a cancel or a timeout. The few stderr matches
  (`missing_attribute`, `failing_attribute`, `is_missing_output`) match exact
  Nix wording.
- Sharded evaluations share one slot pool, sized by CPU and half the free memory.
- Never reload fully when only the output path changes (`hub::target::set_managed`).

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
- `drakeflake_evaluate`'s `Cache` answers with options, values, packages, users
  and hosts. File names, formats and the search stamp stay private to the crate.
  An unreadable file counts as absent and is evaluated again.
- A page that needs one expression gets a function in `drakeflake_evaluate`
  that caches its answer with `keyed::cached_or`, keyed by the fingerprint.
- Values, checks and package details are asked with `Worker::ask`
  (`hub/evaluation/worker.rs`). Post an answer only through `Job::post`, so it
  never arrives behind the reset of the next load. The questions of the pages use
  the same job (`hub/ask.rs`).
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

## Files of the user

- Every change of a file the user wrote is a `ChangeSet` (`hub/changeset.rs`).
  State what it `Affects` and which values it is checked by. Diff, syntax check,
  write of all or none, `flake.lock`, reload, the check afterwards, undo and
  commit follow from it. Never write such a file in another way.
- A project folder outside of the loaded flake is a `ChangeSet` with
  `in_project`. It loads and checks nothing, and locks only a new `flake.nix`. An
  empty `before` stands for a file that is created. Only `.nix` files and
  `.envrc` can be, and never over a file that exists (`changeset/place.rs`).
- `Affects::Anything` loads the flake again. Use it unless every changed option
  is known.
- Only `.moving()` commits, and only when git had no other changes in the files.
- Own files never go through the root helper. A generated file in the set is a
  `Handover` and does.
- A plan starts with `Planning::start`, which reads the imports once. Take files
  from its `Files`, so an edit knows whether NixOS or Home Manager imports them.
- What a page may write into an own file is decided in `ownfiles/typed.rs`,
  without an evaluation.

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
- `Operation` lists every operation, and whether the pages see it run. A test
  fails when a shown one has no text in `src/qml/main/operations.js`.
- `Running(true)` and `Finished` post under the slot lock, so a new start never
  overtakes the old end.
