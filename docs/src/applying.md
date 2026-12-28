# Reviewing and applying

Every change you stage collects on the **Changes** page. From there you check
your changes, preview the files they produce and apply them to your system.
This page also covers the **Console**, git commits and the **History** page.

The sidebar entry shows the number of pending changes, for example "Changes
(3)". With nothing staged, the page says **Nothing staged**.

While saved settings are not applied, a banner stays on this page and on the
**Overview**, even after a restart of the app. It goes away when you rebuild,
when you put the earlier file back, or when the running system changes in
another way. After a failed apply, the banner leads to the **Console**.

The banner also stays after **On next boot**, after **Until reboot** and after
you switched to an older generation, because the settings then do not run now or
do not start with the next boot.

![The Changes page with seven pending changes](images/changes.png)

## Before you start

- Select a system in the [setup assistant](setup.md).
- Import the generated file in your configuration (see
  [the setup assistant](setup.md#3-import)). Without the import you can only
  save.

## Check your staged changes

The top of the page shows the system the changes are for (**Target:** flake and
host) and the generated entry file (**File:**).

### Pending changes

**Pending Changes** lists each staged change:

- an option with its new value, for example "Set to true",
- a package to add or remove (**Add package**, **Remove package**), for the
  system or for a user,
- an [unfree or insecure package](packages.md#allow-unfree-insecure-and-broken-packages)
  that nixpkgs may build (**Let nixpkgs build it**),
- a package from [another channel](packages.md#take-a-package-from-another-channel)
  or a pull request, and a new revision of such a source,
- a [customised package](packages.md#customise-a-package), with the names of what
  you changed,
- a setting to remove from the generated file.

Under each option you see its [specialisation](options.md#specialisations),
priority, input mode and host scope when they are not the defaults, and the
result of the type check. While the app checks the values, a message says
"Checking staged values against your configuration's option types…".

- To see the details of an option or a customised package, click it.
- To unstage a change, click **Unstage** (the undo button) at the end of its
  row.

When you stage something on another page, a note with **Show Changes** leads
here.

### Hand a setting back to your configuration

**Managed by DrakeFlake** lists what the generated file already sets. To hand a
setting back to the rest of your configuration, click **Remove** (the delete
button, tooltip **Stage removal**) next to it. This stages its removal. The
setting leaves the generated file when you apply.

To keep the setting but hold it in a file you wrote, click **Move to My Files…**
next to it. See
[Move a setting to your own files](options.md#move-a-setting-to-your-own-files).

![Settings already saved in the generated file](images/managed.png)

### Warnings

Messages above the list warn you when something would keep your changes from
working:

- "Your configuration does not import … yet": add the import line (see
  [the setup assistant](setup.md#3-import)).
- "… is not tracked by git, so the flake cannot see it": click
  **Track in Git**.
- The generated file is outside the flake, or the flake is not a local folder.
  When the selected system has a problem, the message has an **Open Settings**
  button that opens the settings.
- "… staged value(s) do not match their option type. Fix or unstage them to
  apply." You cannot apply until you do.

Each of these has an entry in [Troubleshooting](troubleshooting.md).

## Preview the generated files

To see the files exactly as they would be written, click **Review and Apply…**.
With nothing staged, the button is **Preview File**. The page has syntax
highlighting. With a split layout, each file has its path as a heading. The line
`drakeflake-state`, which holds the settings for the app, is shortened. **Copy**
copies the files in full.

![Preview of the generated files next to the Changes list](images/preview.png)

## Check the impact

**Check Impact** builds the system with your staged changes and compares it
with the one that runs. The staged changes are not saved, and nothing is
activated. The button only exists for the host of this machine.

![The impact of the staged changes with units and packages](images/impact.png)

The page lists, from top to bottom:

- **Watch Out For**: no room on `/boot`, a new kernel that needs a reboot, a
  restart of the display manager or the network, containers that go down, mounts
  of containers whose folder does not exist, ports the firewall opens or closes,
  and removed users.
- **Units (Estimate)**: what stops, restarts, reloads or starts.
- **Packages**: new, removed and changed versions, and how much the system
  grows. **Show Why** at a new or changed package opens its
  [dependencies](installed.md#follow-a-dependency) in the new system.
- **Settings**: each staged option with its value before and after. An option
  that keeps its value says so, for example because another definition wins.

The units are an estimate, because the exact answer of NixOS needs root. Mounts,
swap and the units of your own user session are not part of it.

If the downloads do not fit into `/nix`, nothing is built and the page says how
much room they need. What your machine builds itself has no known size, so the
build can still run out of space.

If you change the staged changes, save or reload the flake afterwards, the page
says that the result is old. Click **Check Impact** then.

> **Note:** The button is **Save and Check Impact** when a staged expression
> holds a relative path such as `./secrets.yaml`, when you added a module of
> nixos-hardware, or when a customised package has a patch. These only work
> inside of the flake, so the files are written before the build.

The check only works when your configuration imports the generated file by its
path. With `(import ./drakeflake.nix)` it stops with a message. Remove the
`import` and the brackets, or save the changes and check again.

On a nix-darwin system the page shows packages, sizes and settings only.

## Applying

1. Click **Review and Apply…** and read the files.
2. Choose how to apply them in the list next to **Apply:**.
3. Click the button in the toolbar. Its text follows the choice.

> **Warning:** **Apply** changes the running system and asks for your password.
> To go back, switch to an earlier generation on the
> [Generations](maintenance.md#generations) page.

| Choice                         | What it does                                                                              |
| ------------------------------ | ----------------------------------------------------------------------------------------- |
| **Switch now**                 | Write the files, build the system and switch to it. It also becomes the default at boot.  |
| **Switch with a safety timer** | Like the above, but the previous system comes back unless you confirm within two minutes. |
| **Until reboot**               | Build and activate the new system now, without making it the default at boot.             |
| **On next boot**               | Build the system and make it the default from the next boot on.                           |
| **Test build only**            | Write the files and build the system without activating it.                               |
| **Try in a VM**                | Write the files, build the system and start it in a virtual machine.                      |
| **Save only**                  | Write the files without building. The **Changes** page says when it is done.              |

With **Ask again after the build, before it is activated**, the app builds first,
shows what changes (packages, versions, size) and asks before it goes on. The
box is ticked at first and only shows for the choices that can ask.

If another host of the flake is selected, the app asks before it changes this
machine: "This machine is … Switch it to …?" For **Until reboot** it asks "Run it
as … until the next boot?", and for **On next boot** "Start it as … from the next
boot on?" The question comes before anything is saved or built, and **No** leaves
everything as it is. The app does not ask
when `networking.hostName` of the selected host is the name of this machine.

To drop every staged change, choose **Discard All** in the menu (⋮) of the
**Changes** page.

**Discard All** does not ask first. A note with **Undo** shows for some seconds
and brings the changes back. After that they are gone, because the **History**
page only holds saved settings.

A value that you typed for an option but did not stage is not part of an apply.
The page names such options.

Which choices exist depends on the host (see [nix-darwin systems](darwin.md)):

- A nix-darwin host has no choice for a test, the safety timer, the next boot or
  a VM.
- A host of the other platform than this machine (a nix-darwin host on Linux, a
  NixOS host on a Mac) can only be saved. The page then says so, for example
  "This is a nix-darwin host. On this Linux machine it can only be saved.", and
  **Save only** is the only choice.

### Try changes in a VM

**Try in a VM** starts the changed system in QEMU, next to the running one.
Nothing is activated on this machine. The files are written though, so the
next rebuild includes the changes. Take them back on this page if you do not
want them.

The VM has an empty disk and none of your passwords. See
[Try in a VM](maintenance.md#try-in-a-vm) for how to log in, and for other
hosts of the flake.

### Apply with a safety timer

Choose **Switch with a safety timer** for a change that could lock you out, such
as the network, the firewall, SSH or the graphics driver.

![The question of the safety timer](images/safety-timer.png)

1. The app saves, builds and activates the new system.
2. It asks **Keep the new system?** and counts down from 120 seconds.
3. Check that everything still works, then click **Keep**. Only now the new
   system becomes the default at boot.

The previous system comes back when you click **Go Back Now**, when the time is
up, when you cancel, and when the app or your session ends. A reboot during the
countdown starts the previous system too. If the new system cannot be activated
at all, the app does not ask and goes back at once.

The changed files stay. Take the change back on this page before the next
rebuild. What a service of the new system wrote, such as a migrated database, is
not undone.

The timer needs the installed app, because only its root helper can go back
without you. Its messages are in `journalctl -u drakeflake-go-back`.

### What happens when you apply

1. The app renders the generated files and checks their Nix syntax.
2. It refuses to rebuild if your configuration does not import the generated
   file. **Save only** still works.
3. It backs up the current entry file (see [History](#history-and-restoring)).
4. It writes the files. If it may not write to the flake folder (for example a
   root-owned `/etc/nixos`), it asks for your password and writes them with the
   helper.
5. It marks new files for git (`git add --intent-to-add`).
6. It builds the system as your user, with `nh os build` or, without nh,
   `nixos-rebuild build`.
7. It activates the built system as root through the helper, asking for your
   password.

Steps 6 and 7 are how a NixOS host is rebuilt when the privileged helper is
installed. In the other cases the build and activation run in one go:

- Without the helper, `nh os <mode>` builds and activates and asks for root
  itself.
- Without nh, `nixos-rebuild <mode>` runs as root through `pkexec`, `run0` or
  `sudo`.
- A nix-darwin host with nh builds as you with `nh darwin build`. Then one
  macOS administrator dialog runs a script that points the system profile
  at the new system and activates it.
- A nix-darwin host without nh runs `darwin-rebuild switch` as root after
  the macOS administrator dialog, so the build runs as root too.

### Follow the progress

The window switches to the **Console**, where you follow the output. While it
runs, the banner says **Working… output appears below.** and the status bar
says **Applying changes…**. While the dialog of polkit waits for your password, the
status bar says **Waiting for your password…**. The dialog can be behind the
window. Each step reports how it ended, so a successful
apply shows "Finished successfully." more than once. Activating the built
system prints little. The Console says "Activating the system (asks for
administrator rights)…" before the dialog opens and then only reports how it
ended. With **On next boot** it says "Making the system the default at boot"
instead. A failed activation shows what it wrote.

- When it worked, the output ends with "Finished successfully." and the banner
  says what happened to the system: **The new system is active.**, **The new
  system starts with the next boot.** or **The new system is active until the
  next boot.**
- When it failed, the banner says **Failed. Check the output below.** If the
  generated file can be put back, it adds "You can restore the previous file."
  and the console shows **Restore Previous File**.
- When you cancelled it, the banner says **Cancelled.** and offers the same
  restore. The button on the **Changes** page tries again the way you chose, for
  example **Rebuild for the Next Boot**.
- When you answer **No**, when the password is cancelled, wrong or too late, and
  when the safety timer goes back, the banner says so. The run then counts as
  cancelled, not as failed.

If applying fails, see [Troubleshooting](troubleshooting.md).

### Ask again after the build

With nh, the app can show what a rebuild changes before it switches to it.

1. Click **Review and Apply…** in the toolbar.
2. The app opens a page with the generated file. Read it, choose **Switch now**
   and tick **Ask again after the build, before it is activated**. Then click
   **Apply**.
3. The app saves the files, builds the system and prints the package
   differences in the **Console**.
4. A bar with the question appears at the top of the window, for example "Switch
   to the new system?" Click **Yes** to go on or **No** to stop.
5. After a **Yes**, the app asks for your password and activates the system
   through its helper.

For a nix-darwin host the app runs `nh darwin build`, prints the package
differences itself and asks the same question. Clicking **Yes** points the
system profile at the new system and activates it after one macOS
administrator dialog.

Without nh, the page has no such box and switches right after the build. Without
the helper, `nh os <mode> --ask` builds, asks and activates.

## The Console

The **Console** shows the output of everything the app runs for you: builds,
updates, comparisons and cleanups. Each command is shown before its output.
Before anything runs, it says **No output yet**. The newest 5,000 lines are
kept.

The view follows the newest line. Scroll up to read earlier output, and it stays
where you are while more arrives. It follows again once you are back at the end,
and when another command starts.

- **Cancel** stops the running command.
- **Copy** copies the whole output.
- **Clear** empties the console.
- **Restore Previous File** appears after a failed apply. It puts the generated
  file back as it was before and stages the changes again.

### Closing the window during a run

If you close the window while a command is running, the app asks first. The
question names what is running and what stopping it leaves behind, for example
**Quit while the system is being rebuilt?**

- **Keep Running** closes the question and leaves the window and the command
  alone.
- **Stop and Quit** cancels the command and closes the window once it has stopped, or
  after a few seconds at the latest.

Cancelling first sends Ctrl+C to the command, then asks it to terminate, and
only then kills it. Without a running command the window closes at once.

### Questions and password prompts

Most password prompts are your desktop's polkit dialog (on a Mac the macOS
administrator dialog). When there is no setuid `pkexec`, the app uses `run0` or
`sudo` instead and says so in the console. `run0` waits 25 seconds for the
dialog and then fails with `Connection timed out`. The build is kept, so
**Rebuild and Switch** asks again right away.

When a program asks something itself, a bar with the question appears at the top
of the window, on every page. For a yes or no question, click **Yes** or **No**.
For a password, the passphrase of an SSH key or a PIN:

1. Type it.
2. Click **Send** or press <kbd>Enter</kbd>.

The bar stays until you answer or cancel the command. If you are typing in
another field when it appears, the keyboard stays there.

The password is passed to the program only. It is never shown or written to the
log, and the prompt line is hidden from the output.

See [Privacy and security](security.md) for what runs as root.

### When something fails

If a build, a switch or loading your flake fails, a message above the output of
the **Console** says what the error means. It names the setting, the package or
the file with its line, as far as Nix tells them. The buttons open the place
where you can fix it, and none of them changes your configuration.

| The message is about                                | Buttons                                        |
| --------------------------------------------------- | ---------------------------------------------- |
| An undefined name or a syntax error                 | **Open in Editor**                             |
| An attribute or a package that does not exist       | **Open in Editor**, **Search Packages**        |
| An option that does not exist                       | **Open Upgrade Assistant**                     |
| A value of the wrong type, two values or none       | **Show Setting**                               |
| A value that depends on itself                      | **Find the Files**                             |
| A failed check of your configuration                | **Show Setting** or **Open Upgrade Assistant** |
| An unfree or insecure package                       | **Allow…**                                     |
| A broken package or two packages with the same file | **Show Package**                               |
| A download with another hash                        | **Copy New Hash**, **Open in Editor**          |
| A package that does not build                       | **Show Build Log**, **Show Package**           |
| A full disk                                         | **Open Cleanup**                               |
| A failed download                                   | **Try Again**                                  |
| A unit that did not start                           | **Show Log of the Unit**, **Go Back…**         |
| A file that git does not track                      | **Track in Git**, for the generated file       |

- **Open in Editor** is only there for files of your flake. The message names a
  file of nixpkgs or of another input without a button.
- **Show Package** and **Allow…** need a package that you manage or staged with
  DrakeFlake. If the package that fails is a dependency of another one, the
  message only names it.
- For a value that depends on itself, Nix does not say which setting causes it.
  The message lists the settings you changed since the last build that worked.
  **Find the Files** evaluates the configuration again and names the files of
  your flake that the error goes through. If you edited a file by hand, look
  there first.
- If a unit did not start, the new system already runs. **Go Back…** opens the
  [generations](maintenance.md#generations), where you can switch to the one before.
- Copy a new hash only if you changed the version or the address of the
  download. Otherwise the file was changed at its source, which can be an
  attack.

The app compares the output with errors it knows and asks no service. If it does
not know the error, the message says "Nix stopped with this message:" with the
last error, and **Copy** copies that text. The whole output stays in the
**Console**. A run that you cancel is not explained, and neither is the output
of the **Fleet** page.

If the flake cannot be loaded, the same message appears below "No system
selected" or "Could not load the options". On the **Changes** page it appears if
a staged value does not evaluate.

## Git

Flakes only see files that git tracks. When the app creates a new generated
file inside a git repository, it marks the file with
`git add --intent-to-add`. The flake then sees it without a commit. If that
fails, the Changes page shows a warning with a **Track in Git** button.

### Automatic commits

With **Commit the changes on apply** on (the default), every successful apply
commits the generated files it wrote or removed, and `flake.lock` when the
rebuild changed it. Your other changes in the flake folder stay uncommitted:

- The subject is `drakeflake: update config`. The body lists the changed
  settings and re-pinned inputs, for example `- nixpkgs: 1a2b3c4 -> 5d6e7f8`.
- A secret file that you added to git on the [Secrets](secrets.md) page since the
  start of the app is part of the commit.
- A flake without a git repository gets one first, and its first commit holds
  the whole flake folder.
- In a larger repository, only the flake folder is committed.
- Without a git name and email, the author is
  `DrakeFlake <drakeflake@your-hostname>`.

Nothing is committed when the rebuild fails. The next successful apply then
commits the generated files that were written or removed in the meantime. Git
hooks and a passphrase prompt for signing have 15 minutes to finish. Nothing is
ever pushed. If git
refuses (for example in a root-owned `/etc/nixos`), the console shows a
warning. To commit yourself, switch it off in [Settings](settings.md#applying)
under **Applying**.

### Your own files and commits

An automatic commit treats a change of a file you wrote as follows:

| Action                        | Commit                                                          |
| ----------------------------- | --------------------------------------------------------------- |
| **Move to My Files…**         | One commit with both files, as soon as the new value is checked |
| **Let DrakeFlake Manage It…** | The same as for a move                                          |
| **Change in This File…**      | None. Commit the file yourself                                  |
| **Write to My File…**         | None. Commit the file yourself                                  |
| **Edit the Expression…**      | None. Commit the file yourself                                  |
| **Add to My File…**           | None. Commit the file yourself                                  |
| **Remove from This File…**    | None. Commit the file yourself                                  |
| **Remove from My File…**      | None. Commit the files yourself                                 |
| **Rename in My Files…**       | None. Commit the files yourself                                 |
| **Undo** of any of them       | None. After a committed move, the next one has both files       |

A commit holds whole files. If your own file had other uncommitted changes before
the move, nothing is committed and the Console says so. Commit the files yourself
in this case.

A move is not committed when the value changed or could not be checked. If you
keep such a move, the next automatic commit contains your own file as well. If
the file has other changes by then, the commit leaves it out and the Console
says so. Commit the file yourself in this case. The app remembers the file only
until it is closed.

If the flake has no git repository yet, the first automatic commit creates one
and holds the whole flake folder, with every file you changed until then.

## Fetch and pull

The card **Git Remote** at the end of the **History** page compares the checked
out branch of your flake with the remote branch it follows. It shows the last
fetch, the number of files with uncommitted changes and the folder of the flake,
if the flake is not at the top of its repository.

The card only knows what was fetched before. To get new commits:

1. Click **Fetch**. It runs `git fetch` for the remote of the branch and changes
   no file of the flake.
2. The card lists the commits that are not here yet, newest first.
3. Click **Pull**. It fast-forwards the branch to the commits that were fetched
   and loads the flake again. Staged changes stay staged. **Pull** does not fetch
   again.
4. Rebuild to use the new configuration.

Git runs in the [Console](#the-console), so it can ask there for a passphrase,
a touch of your security key, or whether you trust a new host key. While another operation runs, both buttons are
off.

**Pull** never merges, rebases or stashes, and nothing is pushed. In these cases
you need a terminal:

| The card says                         | What to do                                                                                                  |
| ------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| … and … have diverged                 | Both sides have commits the other one does not have. Run `git merge` or `git rebase`.                       |
| … follows no remote branch            | Run `git branch --set-upstream-to=origin/main` with the names of your remote and branch.                    |
| No branch is checked out              | Run `git switch` with the name of your branch.                                                              |
| Git did not pull, because …           | The new commits change files that you changed too. Commit or undo these changes, then click **Pull** again. |
| Git did not pull. The Console shows … | Git refused for another reason. For example, a new file would replace one that `.gitignore` leaves out.     |

> **Note:** The hooks of the repository run as they do in a terminal, for example
> `post-merge`. Git LFS needs this hook to check out its files.

When commits were fetched and not pulled, the [Overview](overview.md) says so.
The tray can fetch on a schedule, see
[Update notifications](settings.md#update-notifications).

## History and restoring

Every save keeps the settings it replaced. The **History** page lists these
earlier states, newest first. For each one it shows:

- when it was replaced ("Replaced …"),
- how many settings and packages it holds,
- what restoring it would change. A long list ends with "… and … more".

A state that matches the current settings says **Same as now** and cannot be
restored. **Refresh** reads the list again. Before the first save the page says
**No earlier settings yet**.

![The History page with one earlier state](images/history.png)

To go back to an earlier state:

1. Open the **History** page.
2. Click **Restore** on the state you want. The app writes those settings back
   and keeps the current ones in the history. The window switches to the
   **Console**.
3. Rebuild to use them, for example with **Rebuild and Switch** on the
   **Changes** page.

> **Note:** **Restore** does not ask first. It saves the generated file like
> **Save only** does, with the same checks and the same automatic commit, so your
> running system changes only when you rebuild. To undo a restore, restore the
> state it replaced.

### Compare two commits

The list above only covers what DrakeFlake wrote. To see every option your
configuration sets differently, including the ones in your own files, compare
two commits:

1. Click **Compare** on an entry. The app compares the last commit before that
   state was replaced with now.
2. To compare other commits, click **Compare Commits…** in the toolbar or choose
   them under **From** and **To**. **Now** is the flake with your uncommitted
   changes.
3. Click **Compare** in the toolbar.

Both need a flake in a git repository.

![An option that changed since an earlier commit](images/compare.png)

Each option is marked **newly set**, **changed** or **no longer set**, with the
part of the value that differs. In a list, a line with **+** came and a line with
**−** went. Click an option to open its details.

- Options that keep their default are not compared, so an update of the inputs
  that only moves defaults or package versions shows nothing. Use the comparison
  on the [Generations](maintenance.md#generations) page for packages.
- Home Manager settings are included. A user whose settings do not evaluate on
  one side is left out, and a message says so. Another message says how many
  options are left out because they do not evaluate on one side.
- A comparison with **Now** is forgotten when you save or open the page again,
  because the flake can have changed.
- A commit is evaluated the first time, which takes about as long as loading
  your configuration. The results of the last six commits are kept.
- An old commit may no longer evaluate, for example when an input is gone. The
  error of Nix is shown then.

The flake needs a git repository. The list holds the newest 200 commits that
changed something in the flake folder.

### Where the backups are

The backups are stored outside the flake, in
`~/.local/state/drakeflake/backups/` (or under `$XDG_STATE_HOME` when it is
set). They are never imported or committed.

## Related

- [Generations, cleanup and actions](maintenance.md)
- [nix-darwin systems](darwin.md)
- [Privacy and security](security.md)
- [Troubleshooting](troubleshooting.md)
