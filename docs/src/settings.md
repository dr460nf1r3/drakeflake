# Settings

The Settings page sets the system the app manages, how it splits its
generated files, committing, the tray, highlighting, appearance and logging.
Each section below matches a section of the page. The sections are split into
four tabs:

| Tab               | Sections                                                                                                           |
| ----------------- | ------------------------------------------------------------------------------------------------------------------ |
| **System**        | [Flake and Host](#flake-and-host), [Targets](#targets), [Generated files](#generated-files), [Applying](#applying) |
| **Notifications** | [Update notifications](#update-notifications)                                                                      |
| **Integrations**  | [Fleet](#fleet), [Pull requests](#pull-requests), [KRunner](#krunner)                                              |
| **App**           | [Code highlighting](#code-highlighting), [Appearance](#appearance), [Troubleshooting](#troubleshooting)            |

## Before you start

An apply only changes the generated files. The rest of your configuration
changes [only on request](faq.md#does-drakeflake-change-my-own-nix-files). Import
the entry file once from your host configuration, so the flake uses the generated
files:

```nix
imports = [ ./drakeflake.nix ];
```

The [setup assistant](setup.md#3-import) shows the line for your flake and
checks the import.

![The System tab of the Settings page](images/settings.png)

## Flake and Host

- **System flake:** the folder that holds your `flake.nix`, for example
  `/etc/nixos` or `~/nixos-config`. When empty, the field shows the default
  folder. **Browse…** opens a folder chooser. A `path:/folder` reference inside
  a git repository is opened as the plain folder. Nix then reads only files that
  git knows, and ignored files are not copied to the store.
- **Host:** the configuration of this machine (`nixosConfigurations.<host>` or
  `darwinConfigurations.<host>`). Choose it from the list or type its name.
  Once the host is loaded, the label shows its kind, "Host (nixos):" or
  "Host (darwin):". A flake can use the same name for a system and a home. The one
  you choose from the list is saved with its kind. If you type a name, the first
  configuration with this name is used.
- **Output file:** where the app writes its generated entry file. Leave it empty
  for the default, `drakeflake.nix` next to `flake.nix`. The empty field shows
  that default, for example `/etc/nixos/drakeflake.nix (default)`.
  - **Choose File…**: pick a `.nix` file.
  - **Choose Folder…**: pick a folder, for example `/etc/nixos/modules`. With a
    split layout the app writes `default.nix` there, so you import the folder.
    With a single file it writes `drakeflake.nix` there.
  - **Use Default**: clear the field, so the app writes `drakeflake.nix` next
    to `flake.nix`.

  The file must be inside the flake, because a flake can only import files
  from its own folder. **Writes to:** shows the file that will be written.
  These buttons only fill the field. Nothing changes until you click **Use This System**.

- **Use This System**: switch to the flake, host and output file entered above.
  This changes the loaded [target](targets.md). Staged changes are kept per
  flake and host, so switching does not lose them.
- **Refresh**: read options, values and packages again. Cached data is
  reused when your flake has not changed.
- **Rebuild Caches**: forget the cached option, value and package indexes and
  the list of hosts, and evaluate everything again.
- **Setup Assistant…**: open the [setup assistant](setup.md).
- **Take the Tour**: start the [tour of the app](tour.md), or go on where you
  stopped it.

### Switch to another flake or host

1. Pick the folder with **Browse…** next to **System flake:**.
2. Choose the host from the list next to **Host:**.
3. Optionally set **Output file:**.
4. Click **Use This System**, or press Enter in one of the two text fields (see
   [Keyboard](introduction.md#keyboard)). The button stays disabled while the
   flake field is empty and while the app applies, updates or cleans up. If the
   app refuses the output file, the reason is shown below the buttons.

The app then loads the new system. The status bar shows what it is doing, for
example "Reading hosts from the flake…". When loading fails, an error message
appears at the top of the Flake and Host section. See
[Troubleshooting](troubleshooting.md).

> **Note:** Changing the output file does not move or delete the files the app
> wrote before. If your configuration does not import the new file yet, the
> Console warns "Your configuration does not import … yet". Change your import
> as it says, or applied changes have no effect. The exception is a change
> between `drakeflake.nix` and `default.nix` in the same folder. The app then
> takes over the settings of the old entry file, and the next save backs up that
> file and removes it. An output file of another target is never removed.

### Reload or rebuild the data

- Click **Refresh** after you changed your flake outside the app. The
  status bar shows the loading steps. The pages show the new values when it is
  done.
- Click **Rebuild Caches** when the app shows outdated options or packages even
  after **Refresh**. The status bar shows steps such as "Building the
  option index…".

> **Note:** **Rebuild Caches** empties the cache folder of this flake and host
> under `~/.cache/drakeflake/` (or `$XDG_CACHE_HOME/drakeflake/`). Your flake
> is not touched. The next load evaluates everything
> again, which takes longer than a load from the cache.

## Targets

The saved flakes, with **Add Target…**, their order and **Tray checks**. See
[Targets](targets.md).

## Generated files

**File layout:** decides how the settings are split over files:

- **Area and module (services/openssh.nix)**: one file per area and module.
  Options with a short name, such as `networking.hostName`, go into the area's
  file (`networking.nix`).
- **By area (services.nix)**: one file per top-level area.
- **Single file**: everything in the entry file.

With a split layout, the entry file only imports the other files. They live in
a folder next to it:

- `drakeflake/` for `drakeflake.nix`
- the same folder when the entry file is a folder's `default.nix`

Packages of the system go into `packages.nix`. Home Manager settings use the
same layout inside `home-manager/<user>/`.

**Custom rules:** one rule per line, in the form `prefix = file.nix`. Settings
whose option name starts with the prefix go into that file, in the folder next
to the output file.

- Rules win over the layout.
- When several rules match, the one with the longest prefix applies.
- Use `environment.systemPackages` as the prefix to move the package list.
- In an output folder with a split layout, `default.nix` is the entry file, so a
  rule for `default.nix` puts the settings there.
- A `#` starts a comment, also after a rule.
- File names may use letters, digits, `.`, `_`, `-` and `/`. `.nix` is added
  when missing.

For example:

```text
services.openssh = remote-access.nix
environment.systemPackages = apps.nix
```

### Change the layout

1. Pick a **File layout:** and edit the **Custom rules:**.
2. Click **Save Layout**. The new layout takes effect with the next save.
   **Writes to:** updates to the new entry file.

If a rule is wrong, a red message below the rules names the line, for example
"line 2: expected `prefix = file.nix`". Nothing is saved until you fix it.

> **Note:** If the change renames the entry file (`drakeflake.nix` and
> `default.nix` in an output folder), your settings are kept. The next save
> writes them to the new entry file, backs up the old generated entry file and
> removes it together with its parts. The Console then says "Change your import
> to …". Until you change the import, your flake does not load the generated
> files. The [History](applying.md#history-and-restoring) page lists the
> backup.

## Applying

**Committing:** **Commit the changes on apply** (on by default) commits the
flake after every successful apply. When the flake has no git repository yet,
the app creates a new one. See
[Automatic commits](applying.md#automatic-commits).

## Update notifications

![The Notifications tab](images/settings-notifications.png)

- **Tray icon:** (on a Mac **Menu bar icon:**): turn on **Start at login** to
  start `drakeflake-tray` (on a Mac `drakeflake-tray-macos`) with your session.
  **Start It Now** starts it right away and reads **Running** while it runs. With **Start at login** on, opening
  DrakeFlake also starts the tray when it is not running.
- **Updates:** **Check the flake inputs at this interval:** turns the update
  check on or off. The field next to it sets the interval in hours (1 to 168,
  default 6). You can type the number with or without the unit.
- **Git remote:** **Check the git remote at the same interval** lets the tray
  run `git fetch` for the flakes it checks and report commits that are not here
  yet. It is off by default. The tray never pulls. See
  [New commits on the git remote](inputs.md#new-commits-on-the-git-remote).
- **Also report:** which local findings the tray shows:
  - **A restart is needed for a new kernel**
  - **System services that failed**
  - **Little disk space left for Nix**
  - **Changes staged here and not applied**

  **Check this machine at this interval:** sets how often it looks, in minutes
  (1 to 60, default 1).

- **Flake changes:** **Evaluate the flake in the background when its files
  change** lets the tray re-read the options and values after your flake
  changes. It is off by default. See
  [Evaluating when the flake changes](inputs.md#evaluating-when-the-flake-changes).

The tray is a small separate program with an icon. It checks your flake
inputs and this machine, and notifies you when something needs doing. On a Mac
the kernel and failed-service boxes are shown but report nothing, because macOS
has no equivalent (see [nix-darwin systems](darwin.md)).

When **Start It Now** works, the icon appears in the panel or menu bar and the
button changes to **Running**. If it cannot start, the Console says "Could not
start the tray: …".

> **Note:** **Start at login** writes a file that starts the tray with your
> session. Turning the box off deletes that file again.
>
> - Linux: `~/.config/autostart/drakeflake-tray.desktop` (or under
>   `$XDG_CONFIG_HOME/autostart/`)
> - macOS: the LaunchAgent
>   `~/Library/LaunchAgents/org.dr460nf1r3.drakeflake.tray.plist`

See [Update notifications in the tray](inputs.md#update-notifications-in-the-tray).

## Fleet

These settings apply to the [Fleet](fleet.md) page of every hive. The section
only shows when the loaded flake has a hive. **More Options** unfolds the rare
deploy defaults.

- **Status checks:** when the app reads the status of the nodes in the
  background:
  - **Only when asked**: never. Use **Check All Nodes** or the button of a row.
  - **While the Fleet page is open**
  - **While DrakeFlake runs** (default)
  - **While DrakeFlake or the tray runs**: as the default, and the tray checks
    the hives chosen under **Tray checks:** at the same interval.

  The field next to it sets the interval in minutes (1 to 1440, default 5).

- **Tray checks:** **Check the loaded hive from the tray** turns the checks of
  the tray on for the loaded flake folder. Other folders with the switch on are
  listed below it, and the button next to a folder stops its checks. The switch
  has no effect while **Status checks:** has another value than **While
  DrakeFlake or the tray runs**. See
  [Checks from the tray](fleet.md#checks-from-the-tray).
- **Wait per node:** how long each node gets to answer, in seconds (2 to 120,
  default 10). A node that does not accept the SSH connection in this time
  counts as offline.
- **Wait after a deploy:** how long the health check after a deploy keeps
  checking a node that is offline, cannot be read or is still starting, in
  seconds (10 to 1800, default 120). See [Health check](fleet.md#health-check).
- **Unit log:** how many journal lines **Show Log of** reads from a node (10 to
  1000, default 50). See [Unit logs](fleet.md#unit-logs).
- **colmena:** which colmena the page runs:
  - **The colmena in PATH** (default)
  - **The colmena input of the flake**: the `colmena` package of the flake's
    own `colmena` input, so the program matches the hive's `makeHive`. The app
    builds it the first time it needs it, and the Console shows the build.
    Choose this when the page says the hive is not compatible with your colmena.

  `DRAKEFLAKE_COLMENA` wins over this setting.

- **Deploy defaults:** the goal and options the deploy sheet starts with for
  every flake. Most map to one `colmena apply` flag, see
  [Deploy options](fleet.md#deploy-options). The sheet remembers the options
  last used for each flake and the options of each node apart, and an option
  saved there wins over these defaults. See
  [Options per node](fleet.md#options-per-node). The app saves a change at
  once, unless a Nix option row is invalid. It then shows why below the
  options and keeps the last valid defaults.
- **nixos-anywhere:** which nixos-anywhere the install sheet runs:
  - **The nixos-anywhere in PATH** (default)
  - **The nixos-anywhere input of the flake**: the `nixos-anywhere` package of
    the flake's own `nixos-anywhere` input. The app builds it the first time
    it needs it.

  `DRAKEFLAKE_NIXOS_ANYWHERE` wins over this setting.

- **Install defaults:** the phases and options the install sheet starts with.
  Each node of a flake remembers its own changes, which win over these. See
  [Install NixOS on a node](fleet.md#install-nixos-on-a-node).

## Pull requests

- **Check GitHub:** who checks the list on the
  [Pull Requests](pull-requests.md) page without being asked:
  - **Only when asked**: nobody. Use **Check Pull Requests**.
  - **While DrakeFlake runs**
  - **While DrakeFlake or the tray runs** (default)

  The field next to it sets the interval in minutes (15 to 1440, default 60).
  Nothing is sent to GitHub while no pull request is tracked.

- **Use the login of the GitHub CLI:** requests carry the token of `gh`, which
  raises the limit from 60 to 5000 requests an hour. Off by default. See
  [Use your GitHub login](pull-requests.md#use-your-github-login).

## KRunner

**KRunner plugin:** says whether KRunner finds the plugin of DrakeFlake, and
where to turn it on or off. The section is hidden on a Mac. See
[KRunner](krunner.md).

## Code highlighting

**Theme:** the syntax highlighting theme for Nix code in previews, values and
the Console. The "Automatic" entry follows your desktop:

- Under Plasma it picks the highlighting theme whose name matches your colour
  scheme or global theme (for example Catppuccin Mocha).
- Otherwise it picks Breeze Light or Breeze Dark by the brightness of your
  colours.

**Preview:** shows the chosen theme.

## Appearance

**Blurred background:** whether the compositor blurs the desktop behind the
window. On a Mac the blur always follows the system, so this choice is hidden
there.

The app asks for the blur through the Wayland protocol
`ext-background-effect-v1`. Compositors that offer it include KWin 6.7, GNOME
51 and niri 26.04. X11 has no common blur protocol, so on X11 the window always
stays solid.

- **Automatic (blur on Wayland)**: asks the compositor for the blur without a
  warning. The background blurs where the compositor offers the effect, and
  stays solid elsewhere.
- **On**: always asks the compositor for the blur, and warns when it does not
  offer the effect. The window then stays solid.
- **Off**: never blur.

On a Mac the system blur is always available, so **Automatic** and **On** both
blur. **Off** takes effect the next time the app starts.

The blurred window keeps 70% of the theme colour, so text stays readable over
a busy desktop. The choice takes effect at once. A line below the choices
says whether the window blurs. When the `DRAKEFLAKE_BLUR` variable is set, that
line says the variable overrides your choice (see
[Environment variables](#environment-variables)).

**Explain terms:** shows a small question mark behind some words, for example
behind **Priority:** and next to the title of a page. It is on at first. See
[Read what a word means](introduction.md#read-what-a-word-means).

## Troubleshooting

- **Log detail:** how much the app writes to its log file: **Errors only**,
  **Warnings**, **Normal (recommended)**, **Debug: every command run** or
  **Trace: also full command output**. A new level takes effect at once. Debug
  messages from the interface itself are added after a restart.
- **Open Log** opens the log file. The Console says "Opened … at line …".
- **Show Folder** opens the folder that holds it. The Console only shows a
  message when the folder cannot be opened.

The section names the log file. It is
`~/.local/state/drakeflake/drakeflake.log` (or under `$XDG_STATE_HOME`), on
Linux and on a Mac. Older logs are kept as `.1` to `.3`. See
[Troubleshooting](troubleshooting.md#the-log-file) for what to look for.

## The configuration file

The settings are stored in `~/.config/drakeflake/config.toml`, or under
`$XDG_CONFIG_HOME` when it is set. The app writes it, so you normally do not
need to edit it. Missing keys take their defaults. A file of an older version
with `[nix]` instead of `[[targets]]` is converted when DrakeFlake starts.

```toml
active = "nixos"           # the target that loads at the start

[general]
highlight_theme = ""       # empty: automatic
log_level = "info"         # error, warn, info, debug or trace
blur = "auto"              # auto, on or off: the blur behind the window (Wayland)
auto_commit = true         # commit the flake after every successful apply
show_terms = true          # a question mark behind words that the app can explain

[[targets]]
name = "nixos"
flake_path = "/etc/nixos"  # the system flake (default /etc/nix-darwin on a Mac)
host = "laptop"            # the host, omit to choose it automatically
kind = "nixos"             # nixos, darwin or home, omit for the first with that name
managed_path = "/etc/nixos/modules/"  # output file or folder, omit for default
tray = true                # the tray checks this flake

[[targets]]
name = "servers"
flake_path = "/home/you/infra"
tray = false

[layout]
mode = "area-module"       # single, area or area-module

[[layout.rules]]
prefix = "services.openssh"
file = "remote-access.nix"

[tray]
updates = true             # check the flake inputs on a schedule
check_hours = 6            # 1 to 168
health_minutes = 1         # 1 to 60
restart = true             # report: a restart is needed for a new kernel
failed_services = true     # report: failed system services
low_space = true           # report: little space left for Nix
staged = true              # report: changes staged and not applied
older_start = true         # report: an older generation was started
new_generation = true      # report: the system was changed outside DrakeFlake
old_generations = true     # report: many old generations to clean up
vulnerabilities = false    # scan the system with vulnix once a day
upgrade = false            # check the settings with the newest inputs once a day
watch_flake = false        # evaluate the flake when its files change
remote = false             # fetch the git remote every check_hours

[fleet]
status_refresh = "app"     # off, page, app or app_tray
status_minutes = 5         # 1 to 1440
status_timeout = 10        # seconds per node, 2 to 120
health_timeout = 120       # seconds after a deploy, 10 to 1800
log_lines = 50             # journal lines of a unit log, 10 to 1000
colmena_source = "path"    # path or flake_input
tray_checks = ["/home/you/infra"]  # flake folders the tray checks with app_tray
nixos_anywhere_source = "path"  # path or flake_input

[fleet.bootstrap]
phases = ["kexec", "disko", "install", "reboot"]
build_on = "auto"          # auto, local or remote
hardware_config = "none"   # none, nixos_facter or nixos_generate_config
copy_host_keys = true
substitute_on_destination = true
print_build_logs = false
show_trace = false
debug = false

# Written by the install sheet, keyed by the flake folder and the node.
[fleet.bootstrap.nodes."/home/user/hive".alpha]
hardware_config = "nixos_facter"
hardware_path = "/home/user/hive/hosts/alpha/facter.json"

[fleet.deploy]
goal = "switch"            # build, push, switch, boot, test, dry_activate or upload_keys
parallel = 10              # 0 means no limit
eval_node_limit = 0        # 0 means automatic
build_on_target = "hive"   # hive, always or never
evaluator = "chunked"      # chunked or streaming
wave_size = 0              # nodes per wave, 0 means all at once
safety_timer = false       # only with the goal switch and without a reboot
upload_keys = true
substitute = true
gzip = true
keep_result = false
force_replace_unknown_profiles = false
reboot = false             # only with the goals switch and boot
show_trace = false
impure = false

[[fleet.deploy.nix_options]]
name = "max-jobs"
value = "4"

# Written by the deploy sheet, keyed by the flake folder. Unset keys use the defaults above.
[fleet.deploy.flakes."/home/user/hive"]
goal = "boot"
parallel = 4
canary = ["alpha"]         # the nodes of the first wave

[fleet.deploy.nodes."/home/user/hive".alpha]
build_on_target = "always" # hive, always or never
upload_keys = false
```

| Key                       | Meaning                                                                                                                                                                                      |
| ------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `general.highlight_theme` | Name of the highlighting theme. Empty means automatic.                                                                                                                                       |
| `general.log_level`       | Detail of the log file: `error`, `warn`, `info` (default), `debug` or `trace`. Also used by the tray.                                                                                        |
| `general.blur`            | Blurred window background on Linux: `auto` (default, blur on Wayland), `on` or `off`. Ignored on a Mac.                                                                                      |
| `general.auto_commit`     | Commit the flake after every successful apply (default `true`).                                                                                                                              |
| `general.show_terms`      | The question marks that explain a word (default `true`).                                                                                                                                     |
| `active`                  | Name of the loaded target. When no target has it, the first one loads and the Console says so.                                                                                               |
| `targets.name`            | Name of a [target](targets.md), 1 to 40 characters. Two targets with one name stop the load.                                                                                                 |
| `targets.tray`            | Whether the tray checks this flake. Unset: only the first target.                                                                                                                            |
| `targets.flake_path`      | The system flake. Default `/etc/nixos`, on a Mac `/etc/nix-darwin`.                                                                                                                          |
| `targets.host`            | The host to manage.                                                                                                                                                                          |
| `targets.managed_path`    | The output `.nix` file, or a folder (an existing one, or a path ending in `/`). Unset: `drakeflake.nix` next to `flake.nix`.                                                                 |
| `layout.mode`             | `single`, `area` or `area-module` (default).                                                                                                                                                 |
| `layout.rules`            | Custom rules, each with `prefix` and `file`.                                                                                                                                                 |
| `tray.*`                  | What the tray checks and how often, see above and [the tray](inputs.md#update-notifications-in-the-tray).                                                                                    |
| `fleet.*`                 | Status checks and deploy defaults of the [Fleet](fleet.md) page, see [Fleet](#fleet). An unknown word stops the load. A number outside its range counts as the nearest limit.                |
| `fleet.deploy.flakes`     | The options the deploy sheet last used, for each flake folder. Each key of `fleet.deploy` can appear here.                                                                                   |
| `fleet.deploy.nodes`      | The options of single nodes, for each flake folder and node: `goal`, `build_on_target`, `upload_keys`, `substitute`, `gzip`, `force_replace_unknown_profiles` and `reboot`.                  |
| `fleet.bootstrap.nodes`   | The install options of single nodes, for each flake folder and node. Each key of `fleet.bootstrap` can appear here, plus `hardware_path`.                                                    |
| `pull_requests.*`         | Who checks the tracked pull requests (`off`, `app` or `app_tray`) and how often, and whether requests use the login of the GitHub CLI (`github_login`), see [Pull requests](#pull-requests). |

### Environment variables

For testing and special setups, these variables override the saved settings
for one run. Blank values count as unset, and the saved settings stay unchanged:

| Variable                          | Effect                                                                                                                                                                                                                                                                                                                                             |
| --------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `DRAKEFLAKE_TARGET`               | Load this saved [target](targets.md). It is applied before `DRAKEFLAKE_FLAKE`, `DRAKEFLAKE_HOST` and `DRAKEFLAKE_MANAGED_FILE`.                                                                                                                                                                                                                    |
| `DRAKEFLAKE_SECTION`              | Open this page first: `overview`, `options`, `tree`, `configured`, `home`, `hometree`, `packages`, `recipes`, `functions`, `generations`, `actions`, `cleanup`, `installed`, `vulnerabilities`, `inputs`, `caches`, `upgrade`, `checkup`, `pulls`, `fleet`, `secrets`, `impermanence`, `history`, `changes`, `log`, `settings`, `docs` or `about`. |
| `DRAKEFLAKE_OPTION`               | Open the details of this option first, for example `services.openssh.enable`.                                                                                                                                                                                                                                                                      |
| `DRAKEFLAKE_HOME_USER`            | The Home Manager user that `DRAKEFLAKE_OPTION` belongs to.                                                                                                                                                                                                                                                                                         |
| `DRAKEFLAKE_PACKAGE`              | Open the details of this package first, for example `firefox`.                                                                                                                                                                                                                                                                                     |
| `DRAKEFLAKE_FLAKE`                | Use this flake instead of the saved one.                                                                                                                                                                                                                                                                                                           |
| `DRAKEFLAKE_HOST`                 | Use this host.                                                                                                                                                                                                                                                                                                                                     |
| `DRAKEFLAKE_MANAGED_FILE`         | Use this output file or folder.                                                                                                                                                                                                                                                                                                                    |
| `DRAKEFLAKE_SETUP=1`              | Open the setup assistant on start.                                                                                                                                                                                                                                                                                                                 |
| `DRAKEFLAKE_BLUR`                 | Blur behind the window for one run: `auto`, `on` or `off` (overrides the saved choice).                                                                                                                                                                                                                                                            |
| `DRAKEFLAKE_SOFTWARE_RENDERING=1` | Draw the window with the software renderer.                                                                                                                                                                                                                                                                                                        |
| `DRAKEFLAKE_EVAL_JOBS`            | How many evaluations run at once (normally chosen by CPU count and free memory, at most 2 on macOS).                                                                                                                                                                                                                                               |
| `DRAKEFLAKE_FUNCTION_INDEX`       | Read the index of the Nix functions page from this file instead of the package's.                                                                                                                                                                                                                                                                  |
| `DRAKEFLAKE_COLMENA`              | Run this colmena program for the [Fleet](fleet.md) page, whatever **colmena:** says.                                                                                                                                                                                                                                                               |
| `DRAKEFLAKE_NIXOS_ANYWHERE`       | Run this nixos-anywhere program to install a node, whatever **nixos-anywhere:** says.                                                                                                                                                                                                                                                              |
| `DRAKEFLAKE_TERMINAL`             | Open terminals with this program, started as `program sh -c command`.                                                                                                                                                                                                                                                                              |

### For packagers and developers

These variables point the app at its own parts. The package sets the ones it
needs, so you should normally leave them unset.

| Variable                  | Effect                                                                                                                                                                                    |
| ------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `DRAKEFLAKE_HELPER`       | Debug builds only: absolute path of the root helper. Otherwise `../libexec/drakeflake-helper` next to the app or `drakeflake-helper` in its folder, in the Nix store for a release build. |
| `DRAKEFLAKE_ELEVATE`      | macOS only: the program the app runs every root command through. It shows the administrator dialog. Unset: `drakeflake-elevate` next to the app.                                          |
| `DRAKEFLAKE_ICON_DIR`     | Folder the tray takes its icons from. Unset: the package's `share/icons` (Linux) or `share/drakeflake/tray` (macOS).                                                                      |
| `DRAKEFLAKE_QML_DIR`      | Folder with the app's QML files (`Main.qml`). The package's wrapper sets it to its `share/drakeflake/qml`. Unset: the source tree, for development builds.                                |
| `DRAKEFLAKE_DOCS_DIR`     | Folder with the user guide's Markdown pages. The package's wrapper sets it to its `share/drakeflake/docs`. Unset: `docs/src` of the source tree, for development builds.                  |
| `DRAKEFLAKE_ICON_RCC_DIR` | macOS only: folder with the icon theme bundles `breeze.rcc` and `breeze-dark.rcc`. The package's wrapper sets it. Unset: the folder baked in at build time, if any.                       |

> **Warning:** In a debug build, `DRAKEFLAKE_HELPER` chooses which program runs
> as root once you enter your password. `DRAKEFLAKE_ELEVATE` chooses the
> program that receives every command meant for root on a Mac. Only set them to
> programs you trust.
> With `pkexec` a helper at another path does not match the app's polkit
> actions, so the password prompt is the generic one instead of the app's own
> (see [Privacy and security](security.md)).

## Related

- [First start: the setup assistant](setup.md)
- [Reviewing and applying](applying.md)
- [Troubleshooting](troubleshooting.md)
