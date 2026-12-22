# Self-test

`scripts/selftest.sh [plain|hm|darwin|missing|hive] [run]` copies a fixture flake to a
temp dir. Do not run it in the repo: the app would `git add` the generated files.

It runs the app headless (`QT_QPA_PLATFORM=offscreen`) and prints `SELFTEST PASS`
or `FAIL`. Shots land in the run's `shots/`. `hm` also runs a real
`nix flake update home-manager` on the copy. Use `console.warn` in steps, because
debug output is filtered.

## Suites

- Every suite runs with a `curl` that answers for `api.github.com/repos` from
  `tests/fixtures/github/curl` and hands all other addresses to the real one.
  Its `gh` prints a made-up token.
- `plain`, `hm` and `darwin` use the fixtures `testflake`, `hmflake` and
  `darwinflake`, in the step order of `SelfTest.qml`.
- `missing` runs only `selftest/missing.js`, with no flake folder.
- `hive` runs only the `selftest/fleet*.js` steps on `hiveflake`, with
  `DRAKEFLAKE_COLMENA` and `DRAKEFLAKE_NIXOS_ANYWHERE` set to the fixture's
  stubs. The stubs print recorded output and never reach a host or a disk.
- CI, `scripts/coverage.sh` and `AGENTS.md` run all five. A new suite goes into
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

## Driving controls

- Reach controls with `test.findChild(item, objectName)` and call signals
  (`button.clicked()`), so the wiring is tested. Calling a model slot directly
  skips it.
