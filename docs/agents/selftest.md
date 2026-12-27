# Self-test

`scripts/selftest.sh [plain|hm|darwin|missing|hive|standalone] [run]` copies a
fixture flake to a temp dir. Do not run it in the repo: the app would `git add`
the generated files.

It runs the app headless (`QT_QPA_PLATFORM=offscreen`) and prints `SELFTEST PASS`
or `FAIL`. Shots land in the run's `shots/`. `hm` also runs a real
`nix flake update home-manager` on the copy. Use `console.warn` in steps, because
debug output is filtered.

## Suites

- Every suite runs with a `curl` that answers for `api.github.com/repos` from
  `tests/fixtures/github/curl` and hands all other addresses to the real one.
  Its `gh` prints a made-up token.
- That `curl` depends on `crates/request`: the address is the last argument,
  `-o` comes before a file, a token arrives through `--config -`, and the last
  line of the answer is the status with the asked details.
- The same `curl` answers for binary caches, Cachix and one patch. The `nix` in
  `tests/fixtures/store` answers for flakes that are read before they are added,
  test builds and the impact check. It hands every other call to the real one. A
  new command of the app that reaches the network or builds needs an answer there.
- The steps of the Dev Shells page work in two throwaway folders of the run,
  `project` and `broken`. The `direnv` of `tests/fixtures/devshell` and the
  terminal of `plain` only record what they are told in `shots/`.
- `systemctl` and `journalctl` come from `tests/fixtures/units`, so no step reads or
  changes a real service. The calls land in `bin/units-calls`.
- `plain`, `hm` and `darwin` use the fixtures `testflake`, `hmflake` and
  `darwinflake`, in the step order of `SelfTest.qml`.
- `plain` also gets a machine that started an older generation, in
  `DRAKEFLAKE_RESCUE_ROOT`. The app reads `run`, `proc/stat` and the system
  profile below it. Its second flake is a git repository with one recorded save.
- `missing` runs only `selftest/missing.js`, with no flake folder.
- `hive` runs only the `selftest/fleet*.js` steps on `hiveflake`, with
  `DRAKEFLAKE_COLMENA` and `DRAKEFLAKE_NIXOS_ANYWHERE` set to the fixture's
  stubs. The stubs print recorded output and never reach a host or a disk.
- `standalone` runs only `selftest/standalone.js` on `homeflake`, a flake with
  `homeConfigurations` and no system. The app runs with `USER=alice` and a
  `HOME` inside the run. `tests/fixtures/home` gives that home two generations.
  The older one has a stand-in for the activation script, so a switch to it, a
  file in the way and the backup are tested. Never let a step switch to a home
  that Nix built. It needs Linux.
- `nix/vm-test.nix` runs the `plain` suite of this script in its guest, with
  `SELFTEST_OFFLINE` when the guest has no network.
- CI, `scripts/coverage.sh` and `AGENTS.md` run all six. A new suite goes into
  all three.

## Environment

| Variable                    | Effect                                                                                                                      |
| --------------------------- | --------------------------------------------------------------------------------------------------------------------------- |
| `SELFTEST_APPLY`            | `save` (default), `build` or empty                                                                                          |
| `SELFTEST_PROFILE`          | `debug` (default) or `release`                                                                                              |
| `SELFTEST_BINARY`           | run this `bin/drakeflake` as is (CI)                                                                                        |
| `SELFTEST_WRAPPER`          | a command in front of the binary, for example `gdb`                                                                         |
| `SELFTEST_ROOT`             | where runs keep their files, default `${TMPDIR:-/tmp}/drakeflake-selftest`                                                  |
| `SELFTEST_DESKTOP_THEME=1`  | desktop colours, fonts and icons                                                                                            |
| `SELFTEST_INPUTS_FROM`      | flake whose nixpkgs provides Plasma's platform theme                                                                        |
| `SELFTEST_MAC_ICONS=1`      | only the macOS icon resources                                                                                               |
| `SELFTEST_TIMEOUT`          | seconds until a run is stopped, default 2400                                                                                |
| `SELFTEST_OFFLINE=1`        | upstream `git` and `curl` fail. The app must not hang                                                                       |
| `DRAKEFLAKE_FUNCTION_INDEX` | an existing function index                                                                                                  |
| `DRAKEFLAKE_COLMENA`        | the `colmena` binary to run. The `hive` suite sets the stub                                                                 |
| `DRAKEFLAKE_NIXOS_ANYWHERE` | the `nixos-anywhere` binary. The `hive` suite sets the stub, which records its arguments in `shots/nixos-anywhere-args.txt` |

## Offscreen limits

- The global menu mirror cannot run offscreen. Qt.labs.platform menus crash
  (exit 139). Test the mirror by hand.
- Shots are grabbed a frame after `test.shot()`. A step that changes the page
  right after a shot needs `delay` or its own step.
- A step without `until` runs `then` in the same tick as `run`. `delay` waits
  after `then`, before the next step. A `ListView` on a page opened in `run`
  has only its first row then, so wait with `until` for the row you check.

## QML errors

A run fails when its log holds a QML error from any file, a warning from a file
in `src/qml`, or a page that the page stack refused. Fix the cause. A Breeze
button that a `Repeater` or a `Loader` creates directly logs
`hasOwnProperty of null` when it goes away. Use `SearchField` instead of
`Kirigami.SearchField` for that reason.

The app turns the warnings of the engine off after the event loop ended
(`quiet_engine.rs`), as every open page logs errors while it is taken apart.

## Driving controls

- `findChild` walks the visual children, so it never finds a dialog, a sheet or a
  menu. Give the page an alias for it, for example `declareDialog`.
- `opened` of a dialog is true only after its animation. Wait for it in `until`.
- An error in `until` counts as "not yet" and is named when the step times out.
- Reach controls with `test.findChild(item, objectName)` and call signals
  (`button.clicked()`), so the wiring is tested. Calling a model slot directly
  skips it.
