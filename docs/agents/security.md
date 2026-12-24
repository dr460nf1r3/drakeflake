# Security, root rights and the helper

User-facing text is in `docs/src/security.md`.

## Untrusted text

- Labels showing flake, package or build text set `textFormat: Text.PlainText`.
- Rich text goes through `Helpers.link(url, label)` or `Helpers.richText(x)`.
  Markdown goes through `app.docText`, which strips images. Flake text placed
  into an app-written Markdown string goes through `Helpers.escapeMarkdown`.
- `main/markdown.js` keeps a tag in docs only where Qt surely sees code. Any
  doubt about a fence or a code span escapes the text. A new exception needs a
  case in `tst_DocText.qml`, which looks for the image that Qt shows.
- Console rows are rich text from `models/console/html.rs`. It escapes program
  output and writes only its own tags and parsed `#rrggbb` colours.
- Links open only through `app.openExternal`, and only for http and https.
- Paths from evaluation are untrusted. An image's `filePath` stays inside the
  image output, QEMU option values double their commas, and only `.nix` files
  reach `xdg-open`.
- The password bar is offered only while the pty has echo off. An unfinished line
  that ends in a colon is then a secret prompt, whatever its words are, so a
  passphrase, a PIN and a translated `sudo` count too. Console passwords are never
  logged.

## Requests from the tray

- `crates/open` holds the message, the socket and both of its ends. The message
  is one JSON object of at most 4096 bytes with a `Section`, a target name and an
  activation token. Never add a path, an option name or a command to it.
- It can also hold the name of a specialisation. The name only preselects an entry
  of the dialog on the Generations page. `refusal` in `hub/generations.rs`
  accepts it only when the generation has it, before it becomes part of a path.
- The file lock `drakeflake-window.lock` decides which window listens, so a socket
  found under that lock is stale and is replaced.
- A self-test run neither listens nor starts the tray. Its steps emit
  `open_requested` of `targetsModel` instead.

## Elevation

- `drakeflake_file::find_elevation` picks, in order: `Elevation::MacDialog` on
  macOS, setuid pkexec, `run0`, and setuid sudo (console only).
- The macOS dialog runs `data/macos/drakeflake-elevate.sh` through `osascript`,
  and sets `SUDO_UID`. It is a plain prefix, so nh accepts it as
  `--elevation-strategy`.
- Never assume the NixOS pkexec wrapper exists.

## Helper

- One polkit action per subcommand. `apply`, `activate` and `install-lock` are
  `auth_admin` without keep. Only `scan-ephemeral` is `auth_admin_keep`.
- `apply` validates paths once, stages every file under a temp name, swaps them
  in with the entry last, and rolls back on failure. Removals are renamed aside
  first and put back on failure too. A removal whose file or folder is already
  gone is skipped, as in the direct writer. The walk uses `openat` with
  `O_NOFOLLOW` (`helper/src/secure.rs`). Each folder is walked and checked
  once per plan, and its files share that descriptor (`secure/folders.rs`), so
  a large plan stays below the fd limit. Each target is checked again on the
  folder descriptor the write or removal uses (`check_overwritable_at`,
  `check_removable_at`), so a file swapped after validation is refused with the
  refusal exit code. As root it enters only folders of
  root or the caller (`PKEXEC_UID`, `SUDO_UID`), refuses world-writable folders
  and root's group-writable ones without the sticky bit, and `fchown`s what it creates to the folder's owner.
  An unprivileged run skips these checks (`secure/owner.rs`).
- A folder root creates changes hands only while it is empty, because the caller
  can swap it for one of root's before root opens it (`hand_over_new_folder`).
- Both writers resolve the plan's paths once (`WritePlan::resolved`) and refuse
  relative paths, `..` and two spellings of one file. A folder that cannot be read
  while resolving is an I/O error, not a refusal. A replaced file keeps its permission bits
  (the helper drops set-id and sticky bits), and a new file is 0644.
- Writer and helper take only a `ValidatedPlan` (`WritePlan::validate` or
  `validate_local`).
- `WritePlan::validate` takes a `Parser`. The helper passes `Parser::At` with
  the `nix-instantiate` it found in its fixed system folders
  (`exec::system_parser`), so root never searches a `PATH` for it. Without one
  it refuses the plan and names the folders.
- `activate guard` starts `drakeflake-helper guard` in the unit
  `drakeflake-guard`. It activates with `test`, waits for `y` on its input, and
  sets the profile and boot entry only then. Anything else, the end of the input
  included, activates the previous system. That run writes to the journal,
  because the terminal may be gone. When `test` fails, it asks only if
  `/run/current-system` is the new system, and goes back otherwise. A failed way
  back is an error only if `/run/current-system` is not the previous system. The app finds the question by
  `drakeflake_plan::guard::WAITING`.
- `install-lock` refuses without `PKEXEC_UID` or `SUDO_UID`.
- The helper never evaluates, builds or updates a flake. Lock updates run as the
  user.
- `scan-ephemeral` reads names and sizes only, with hard visit limits.

## Exit codes

`drakeflake_plan::exit`: 0 done, 2 usage, 3 refused, 4 I/O, 5 a program failed.
The helper never uses pkexec's 126 (dialog dismissed, a cancel) or 127 (not
authorized). `drakeflake-elevate` ends a cancelled dialog with 126.

## Secrets page

- Nothing in the app decrypts. `crates/sops` reads names and recipients only.
- sops runs through `terminal::open`, never in the pty of the Console, whose
  output is logged.
- File names of the flake are untrusted. The script gets them through `quote`,
  and only files inside the flake folder are accepted.
