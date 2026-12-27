# Troubleshooting

Try the quick fixes first. Most problems show up there.

## Quick fixes

- Read the **Console**. It shows the output of everything the app runs, and
  the last lines of a failed command usually name the problem. **Copy** copies
  the whole output.
- Read the messages above the list on the **Changes** page. They warn you when
  something would keep your changes from working.
- Check **Settings → System**. **System flake:** and **Host:** must point at
  your system. Click **Use This System** after changing them.
- Click **Refresh** in **Settings → System** to read options, values and
  packages again.
- Click **Rebuild Caches** in **Settings → System** when search results or
  values look wrong. It forgets the cached indexes and the list of hosts and
  evaluates everything again. This takes as long as
  [the first start](#the-first-start-is-slow).
- If a new system does not work, restart and pick an older generation in the boot
  menu. DrakeFlake can then make it the default and undo the last save, see
  [When you started an older generation](maintenance.md#when-you-started-an-older-generation).
- Look at [the log file](#the-log-file). Set **Log Detail** to
  **Debug: every command run** to see every command the app runs.

## "No system selected"

**Symptoms**

- The pages show "No system selected" with the reason.

**Cause**

The app cannot read your flake or host, for example because the folder does
not exist or the flake does not evaluate.

**Solution**

1. Click **Open Settings**.
2. Check **System flake:** and **Host:**.
3. Click **Use This System**.

![The Options page when the configured flake does not exist](images/no-system.png)

## "The flake does not import the generated file"

**Symptoms**

- The **Changes** page warns "Your configuration does not import … yet".
- Applying stops with "Not rebuilding: the flake does not import …. Add it to
  the imports of host "…" first (Save only still works)."

**Cause**

The flake reads the generated file only when your host configuration imports
it. Until then, applied changes have no effect.

The app looks for the file in the `imports` of your `.nix` files. If it does not
find the file there, for example because `flake.nix` lists it in `modules`, it
asks Nix. When Nix cannot evaluate the host, applying stops with "Nix cannot
tell whether host "…" uses it" and the error of Nix.

**Solution**

1. Open the configuration of your host, for example `configuration.nix`.
2. Add the generated file to its `imports`, for example
   `imports = [ ./drakeflake.nix ];`. The path is relative to the file that
   contains the import. If the output is a folder with a `default.nix`, import
   the folder.
3. Save the file. If your flake is a git repository and the generated file is
   new, make sure git tracks it. The app does this when it writes the file.
   Otherwise click **Track in Git** on the **Changes** page.
4. Open **Settings → System → Setup Assistant…** and use **Check Import** on the last
   step to confirm. See [the setup assistant](setup.md#3-import).

**Prevention**

If you change the file layout or the output location, the name of the entry
file may change (`drakeflake.nix` or a folder's `default.nix`). The Console
tells you which import to use.

## "… is not tracked by git, so the flake cannot see it"

**Symptoms**

- The **Changes** page shows this warning with a **Track in Git** button.

**Cause**

Flakes ignore files git does not track. This also holds for the option manual
and for a colmena or nixos-anywhere that the app builds from the flake's inputs:
if a tracked file imports a new file that git does not track, Nix stops with
"path … does not exist". A flake in a folder without git has no such limit, but
Nix copies the whole folder to its store, which every user can read.

**Solution**

1. Click **Track in Git** on the **Changes** page.
2. Alternatively, run `git add --intent-to-add` on the file yourself.

## "This flake is not a local directory, so it cannot import the generated file"

**Symptoms**

- The **Changes** page warns "This flake is not a local directory, so it
  cannot import the generated file. Point Settings at a local checkout."

**Cause**

The system flake in Settings is not a folder on this machine. The app writes
its generated files into the flake folder, so it needs a local checkout.

**Solution**

1. Check out your flake into a local folder.
2. Open **Settings → System** and set **System flake:** to that folder.
3. Click **Use This System**.

## "… is outside the flake"

**Symptoms**

- The **Changes** page warns that the generated file "is outside the flake"
  and that the generated settings will not be used.

**Cause**

**Output file:** in Settings points to a file outside the flake folder. Flakes
can only import files inside their own folder, so your configuration cannot
import it unless you evaluate impurely.

**Solution**

1. Open **Settings → System**.
2. Set **Output file:** to a path inside your flake folder, or leave it empty
   for the default, `drakeflake.nix` next to `flake.nix`.
3. Click **Use This System**.

## "Staged values do not match their option type"

**Symptoms**

- The **Changes** page shows "… staged value(s) do not match their option
  type. Fix or unstage them to apply."
- You cannot apply.

**Cause**

Staged values are checked against the option's type in the background. At
least one of them failed that check.

**Solution**

1. Find the change in the list. The result of the type check is shown under
   each option.
2. Click the option to open its details and fix the value, see
   [Searching and changing options](options.md).
3. Or click the undo button at the end of its row to unstage it.

## Only "Save only" is offered

**Symptoms**

- The **Changes** page says "This is a nix-darwin host. On this Linux machine
  it can only be saved." or "This is a NixOS host. On this Mac it can only be
  saved."
- **Save only** is the one choice under **Review and Apply…**, and the rebuild
  buttons are hidden.

**Cause**

A host can only be built and activated on the kind of system it describes.

**Solution**

1. Click **Review and Apply…** and then **Save** to write the generated files.
2. Copy or push the flake to the machine the host describes and apply it
   there.

See [Hosts of the other platform](darwin.md#hosts-of-the-other-platform).

## Applying failed

**Symptoms**

- The banner above the **Console** says **Failed. Check the output below.**

**Cause**

The build or the switch failed. The **Console** shows its output, and the last
lines usually name the problem. For the common errors, a second message above
the output says what they mean, see
[When something fails](applying.md#when-something-fails).

**Solution**

1. Read the message above the output and use its buttons. If it only repeats the
   error, read the last lines in the **Console**.
2. Click **Restore Previous File** on the **Console** page to put the
   generated file back as it was before the apply.
3. To go back further, use the **History** page, see
   [History and restoring](applying.md#history-and-restoring).

If the build refuses an unfree or insecure package, see
[Allow unfree, insecure and broken packages](packages.md#allow-unfree-insecure-and-broken-packages).

If the build itself fails, your running system is not changed. Nothing is
committed to git when the rebuild fails, see
[Automatic commits](applying.md#automatic-commits).

> **Note:** **Restore Previous File** only writes the generated file back. It
> does not rebuild. Apply again to use the restored settings.

## A service failed after a switch

**Symptoms**

- The **Console** says **Services that fail since the switch**, or the tray menu
  shows **Failed services**.

**Cause**

The new system is active, but at least one of its services ended with an error.

**Solution**

1. Open the **Services** page. The failed service is at the top.
2. Click it and select **Show Log**. The last lines usually name the problem.
3. Change the option that is listed under **Settings** and apply again. See
   [Services](services.md) for details.

If you need the service right away, go back to the earlier system on the
[Generations](maintenance.md#generations) page.

## "owned by root but writable by its group"

**Symptoms**

- Saving into a flake of root fails, and the message names a folder, for example
  `/etc/nixos: owned by root but writable by its group, remove that right with chmod g-w`.

**Cause**

Every member of the group could replace files in that folder while the
privileged helper writes there as root, so the helper refuses it.

**Solution**

Remove the write permission of the group from the folder in the message:

```sh
sudo chmod g-w /etc/nixos
```

If the group has to keep it, set the sticky bit instead with
`sudo chmod +t /etc/nixos`. Members can then only replace their own files.

## "Could not write domain" when applying on a Mac

**Symptoms**

- Applying fails after the administrator dialog. The **Console** ends with
  lines like these:

```text
system defaults...
sandbox_extension_issue_file failed for /Library/Preferences/SystemConfiguration/com.apple.smb.server.plist: 1 (Operation not permitted)
Error: Could not write domain /Library/Preferences/SystemConfiguration/com.apple.smb.server; exiting
```

**Cause**

macOS protects some preference files with Full Disk Access, and root alone
is not enough to write them. The activation DrakeFlake starts through the
administrator dialog does not have that access. `system.defaults.smb.*`
(for example `system.defaults.smb.NetBIOSName`) writes such a file.

The build succeeded and the system profile already points at the new system.
The activation stopped half way, so settings after the failing one are not
applied yet.

**Solution**

1. Remove the option the message names from your configuration. For
   `com.apple.smb.server` that is everything under `system.defaults.smb`.
2. Apply again. The activation now runs to the end.

To keep the option, apply from a terminal app that has Full Disk Access
(System Settings → Privacy & Security → Full Disk Access) with
`sudo darwin-rebuild switch --flake <flake>`.

## An input was not updated

**Symptoms**

- The Console says "Not updated: … Nix kept its cached version".

**Cause**

Nix could not get the new revision. Usually GitHub's API rate limit was
reached.

**Solution**

1. Wait a while and update again.
2. Alternatively, give Nix a GitHub access token, see
   [GitHub API rate limit](inputs.md#github-api-rate-limit).

## The scan of the root file system fails

**Symptoms**

- The **Impermanence** page shows "Could not list the files with
  administrator rights: …" or "The privileged helper (drakeflake-helper) is
  not installed".

**Cause**

The scan runs as root through the helper. It fails when you cancel the
password dialog, when no polkit agent or `pkexec` is available, or when the
blank snapshot name does not exist on the btrfs file system.

**Solution**

1. Click **Scan Root File System** and enter your password in the polkit dialog.
2. Check the name in **Blank snapshot (btrfs):**. It is the subvolume path
   below the top level of the file system, for example `root-blank`. Leave it
   empty on `tmpfs`.
3. Install the app system-wide so polkit knows its actions (see
   [Installation](installation.md#install-it-system-wide)).

## The banner "This program is older than its interface files"

**Symptoms**

- A banner says "This program is older than its interface files, so some pages
  will not work."

**Cause**

The app's program and its interface files come from different versions, for
example after an update while an old build is still started. The pages would
call functions the program does not have, so the app shows this banner
instead.

**Solution**

1. After updating the package, rebuild your system and start the app again.
2. If you run it from a checkout, rebuild it there.

## The first start is slow

**Symptoms**

- The status bar at the bottom shows work for a minute or more.
- The cards on the **Overview** say that something is still loading.

**Cause**

On the first start, the app builds an option index from your flake,
evaluates the values of the options your files define and indexes packages.
Afterwards the results are cached in `~/.cache/drakeflake/` and only the parts
that changed are evaluated again. The flake's list of hosts is cached too, until
`flake.lock` or one of the flake's `.nix` files changes.

The status bar may say that some options are skipped because they fail to
evaluate. After a change to the flake each of them is tried again. If many option descriptions fail (often because of the removed
`lib.mdDoc`), building the index is slow.

**Solution**

1. Wait for the first start to finish. Later starts use the cache.
2. If the cache looks wrong, use **Settings → System → Rebuild Caches**.
3. If the **Actions** page recommends fixing option descriptions, fix them to
   speed up the index.

## The window stays empty or the app does not start

**Symptoms**

- The window stays empty, or the app does not start.

**Cause**

Hardware-accelerated drawing does not work on this machine. At start the app
tests whether it can draw a frame and falls back to software rendering by
itself when it cannot. It skips that test when `QT_QUICK_BACKEND` or
`QSG_RHI_BACKEND` is set in the environment.

**Solution**

1. Start the app with `DRAKEFLAKE_SOFTWARE_RENDERING=1 drakeflake` to force
   software rendering.
2. If you set `QT_QUICK_BACKEND` or `QSG_RHI_BACKEND` yourself, start the app
   without them.

## "… not found (set DRAKEFLAKE_QML_DIR)"

**Symptoms**

- The app does not start. The terminal and the log show
  `drakeflake: …/Main.qml not found (set DRAKEFLAKE_QML_DIR)`.

**Cause**

The app cannot find its interface files. It looks for `Main.qml` in the folder
named by `DRAKEFLAKE_QML_DIR`. Without that variable it looks in the folder of
the checkout the app was built in. The installed `drakeflake` command sets the
variable for you. The error appears when the program is started another way,
for example the unwrapped program in the package's `libexec/` folder, or a
build from a checkout that was moved or deleted.

**Solution**

1. Start the app with the `drakeflake` command or the **DrakeFlake** menu
   entry, not the program in `libexec/`.
2. If you run it from a checkout, start it with `nix run .` in that checkout.
3. Alternatively, set `DRAKEFLAKE_QML_DIR` to the folder that contains
   `Main.qml`, for example `src/qml` in a checkout.

## The Fleet page shows no nodes

**Symptoms**

The **Fleet** page shows a message above an empty list, and the Console shows
the output of `colmena`. The message is one of these:

- "colmena is not installed. Add pkgs.colmena to your packages, or set
  DRAKEFLAKE_COLMENA to its path."
- "DrakeFlake needs colmena 0.6.0 or newer, found …"
- "… isn't compatible with this version of Colmena. In Settings → Integrations, set
  colmena to the flake input, or run a colmena of the version that the hive's
  makeHive comes from."
- "The colmena input of the flake does not build: …"
- "colmena cannot load the hive: …"
- "colmena needs the flake in a local folder. Load the flake from a folder to
  see its fleet."
- "The colmenaHive output does not evaluate: …"

**Cause**

The app reads the node list with the `colmena` program. colmena refuses a hive
built by `makeHive` of another colmena version, and it cannot read a flake
that is not in a local folder. A hive that does not evaluate fails the same
way it fails in `colmena eval`.

**Solution**

- If colmena is missing or older than 0.6.0, add `pkgs.colmena` to
  `environment.systemPackages` and apply. To use a binary outside your `PATH`,
  start the app with `DRAKEFLAKE_COLMENA` set to its path.
- If the versions do not match, run the colmena from the same input as
  `makeHive`. If the hive uses `colmena.lib.makeHive` from a `colmena` flake
  input, set **colmena:** in **Settings → Integrations** to **The colmena input of
  the flake**. Otherwise set `DRAKEFLAKE_COLMENA` to a matching colmena.
- If the colmena input does not build, the flake has no `colmena` input with a
  `packages.<system>.colmena` output. Set **colmena:** back to **The colmena
  in PATH**.
- If the hive does not load, run `colmena eval -E '{ nodes, ... }: builtins.attrNames nodes'`
  in the flake folder and fix the error it prints.
- If the flake is remote, clone it and load it from the folder in
  **Settings → System**.

Then click **Refresh** on the **Fleet** page.

## A fleet node shows offline or check failed

**Symptoms**

On the **Fleet** page, a node shows **offline** or **check failed** after
**Check All Nodes**, often with one of these lines under it:

- `ssh: connect to host … port 22: Connection timed out`
- `Permission denied (publickey).`
- `Host key verification failed.`
- `sudo: a terminal is required to read the password` and the line "sudo on
  this node asks for a password, which colmena cannot answer."

**Cause**

The app reads the status with `colmena exec`, which runs `ssh` without a
terminal and with `BatchMode=yes`. Nothing can answer a password, a key
passphrase or a host key question. An unreachable node, a missing key, a
changed host key and a `sudo` that wants a password all end the check.

**Solution**

1. Run the same login in a terminal, in the flake folder:

   ```console
   $ colmena exec --on beta -- uptime
   ```

2. For **Connection timed out**, check that the node is up and that
   `deployment.targetHost` and `deployment.targetPort` are right. A node that
   answers slowly may need a longer **Wait per node:** in
   **Settings → Integrations**.
3. For **Permission denied**, add your key to the SSH agent (`ssh-add`) before
   you start the app, or name the key for the host in `~/.ssh/config`.
4. For **Host key verification failed.**, the node's host key changed since
   the first check, for example after a reinstall. Make sure that the change is
   expected, then remove the old key with `ssh-keygen -R <host>` and check
   again.
5. For the `sudo` line, `sudo` on the node asks for a password, which colmena
   cannot answer. The usual fix is to deploy as `root` with key-only root
   login. If you keep a non-root target user, read the trade-off in
   [Nodes with another user](fleet.md#nodes-with-another-user) first.

A message above the list instead of a row status means the check did not reach
any node, for example because colmena could not evaluate the hive. The Console
shows the same message.

## A roll back says the system is no longer on the node

**Symptoms**

After **Roll Back** on the **Fleet** page, the banner says that the recorded
system is no longer on the node, and the Console shows
`Failed: Child process exited with error code: 3`.

**Cause**

The roll back record holds the store path of the system the node ran before
the deploy. The garbage collector on the node removed that path since, for
example through `nix.gc.automatic` or `nix-collect-garbage -d`. The roll back
script checks for `<path>/bin/switch-to-configuration` first and changes
nothing when it is missing.

**Solution**

The record cannot help any more. Bring the node back in one of these ways:

- Deploy the previous state of the flake, for example after `git checkout` of
  the last good commit.
- On the node, list the generations that still exist with
  `nix-env -p /nix/var/nix/profiles/system --list-generations`, then run `nixos-rebuild switch --rollback`
  as root.

To keep the old system for a roll back, run the garbage collector less often,
or keep more generations with `nix.gc.options`.

## Where things are

| What                                                                             | Where                                                         |
| -------------------------------------------------------------------------------- | ------------------------------------------------------------- |
| Settings                                                                         | `~/.config/drakeflake/config.toml`                            |
| Log files                                                                        | `~/.local/state/drakeflake/*.log`                             |
| Backups of the generated settings                                                | `~/.local/state/drakeflake/backups/`                          |
| Staged changes                                                                   | `~/.local/state/drakeflake/staged/`                           |
| Which commit a generation came from                                              | `~/.local/state/drakeflake/saves.json`                        |
| Files you added to git that are not committed yet                                | `~/.local/state/drakeflake/added-files.json`                  |
| Fleet roll back records                                                          | `~/.local/state/drakeflake/fleet/rollback.json`               |
| Tracked pull requests                                                            | `~/.local/state/drakeflake/pulls/pull-requests.json`          |
| Caches (option and package indexes, tried packages, command index, list of apps) | `~/.cache/drakeflake/`                                        |
| Crash report of the last crash                                                   | `~/.cache/drakeflake/crash.log`                               |
| Tray autostart entry (Linux)                                                     | `~/.config/autostart/drakeflake-tray.desktop`                 |
| Tray launch agent (macOS)                                                        | `~/Library/LaunchAgents/org.dr460nf1r3.drakeflake.tray.plist` |

## The log file

The app, the tray and the program for KRunner each write their own log file:

- the app: `~/.local/state/drakeflake/drakeflake.log`
- the tray: `~/.local/state/drakeflake/drakeflake-tray.log`
- KRunner: `~/.local/state/drakeflake/drakeflake-krunner.log`
- a one-off check (`--check-once`):
  `~/.local/state/drakeflake/drakeflake-tray-check.log`

When `XDG_STATE_HOME` is set to an absolute path, the logs are in
`$XDG_STATE_HOME/drakeflake/` instead. Without a usable `HOME`, the app uses a
private folder `drakeflake-<uid>` in the temp dir, and only when that folder
belongs to you and nobody else can enter it. Otherwise it runs without a log
file, backups and cache, and says so. The paths are the same on NixOS and
macOS, and the Linux tray and the macOS menu bar item write the same tray log.

When a log reaches 5 MiB it is rotated. The older logs are kept as `.1`, `.2`
and `.3`, and the oldest one is dropped. Started from a terminal, the app also
prints its log there.

To get more detail, set **Settings → App → Log detail** to one of
these:

- **Debug: every command run** logs every command the app runs.
- **Trace: also full command output** also logs the full output of each
  command.

**Open Log** and **Show Folder** take you to the file. Passwords you type into
the Console are never logged.

## Still stuck?

Open an issue in the
[DrakeFlake issue tracker](https://github.com/dr460nf1r3/drakeflake/issues)
and include:

- the app version from the **About** page,
- whether you run NixOS or macOS,
- the steps that lead to the problem,
- the **Console** output of the failed command (**Copy** copies all of it),
- the log file, recorded with **Log Detail** set to
  **Debug: every command run** while you repeat the steps.

## Related

- [Reviewing and applying](applying.md)
- [Settings](settings.md)
- [Privacy and security](security.md)
- [Frequently asked questions](faq.md)
