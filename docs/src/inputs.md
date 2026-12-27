# Flake inputs

The **Inputs** page lists the inputs of your system flake from `flake.lock`.
For each input you see its source, the locked revision and its date, and
whether upstream has a newer revision. From here you add, update and remove
inputs, and set up update notifications. **Binary Caches** in the `⋮` menu opens the
[list of the servers](binary-caches.md) Nix downloads packages from.

![The Inputs page with home-manager and nixpkgs](images/inputs.png)

## Check for updates

Opening the page asks each source for its newest revision. To ask again, click
**Check for Updates**. The check takes a few seconds and needs the network. It
uses `git ls-remote` for git and GitHub sources and the HTTP headers of tarball
sources.

The header counts your inputs and says how many can be updated, for example
"5 inputs · 2 can be updated". Each row shows the locked revision and its date
("Locked at …"). A flake without inputs or without a lock file shows
**No flake inputs**. If `flake.lock` cannot be read, the page says
**Cannot read flake.lock**.

Each input gets a tag:

| Tag                  | Meaning                                                                                                                                                |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **update available** | Upstream has a newer revision. The row shows "Newest upstream: …" and, where the source supports it, a **see all changes** link to the comparison.     |
| **up to date**       | The locked revision is the newest.                                                                                                                     |
| **pinned**           | The input is locked to a fixed revision in `flake.nix`. There is nothing to update.                                                                    |
| **check failed**     | The source could not be asked. The row shows "Could not check: …" with the reason. Private repositories fail the check rather than ask for a password. |

Some inputs cannot be checked at all: a local path or git repository, a flake
registry entry, or a tarball server without version headers. They get no tag.
The row says "Not checked: …" with the reason.

An input that follows another one ("Follows the input …") is locked together
with that input.

### Inputs of inputs

To see the inputs that an input brings along, click a row that says "… inputs
of its own". Each one is tagged:

| Tag               | Meaning                                                               |
| ----------------- | --------------------------------------------------------------------- |
| "follows your …"  | It uses your input of that name.                                      |
| "same as your …"  | It shares the locked copy of one of your inputs.                      |
| "follows …"       | It follows another input.                                             |
| **separate copy** | It brings a second copy of a repository you already have as an input. |
| **own copy**      | It brings its own copy of something you do not have.                  |

For a separate copy, the app suggests the `follows` line that avoids the second
copy, for example `inputs.home-manager.inputs.nixpkgs.follows = "nixpkgs";`. The
[Check-Up](checkup.md) page can add it for you.

## Preview an update

**Preview** in the `⋮` menu at the top shows what **Update All** and a rebuild
would do. It opens a page next to the list and changes nothing in your flake.

![The preview of an update](images/inputs-preview.png)

The page shows:

- how much is downloaded, how many packages this machine has to build itself and
  how many configuration files it generates,
- the inputs that move, with the old and the new revision,
- the packages of your running system that come in another version. **built
  here** marks those that are not in a binary cache,
- the packages this machine builds, with the time the last build of the same
  package took, if this machine built the one you run. A kernel or a browser in
  this list means a long rebuild.

The app locks the newest revisions in a temporary file and evaluates the system
with it. That takes about as long as the start of a rebuild. If your
configuration does not evaluate with the new versions, the page shows the error,
so you can wait with the update. The [Upgrade Assistant](upgrade.md) lists the
options you have to change first. If the preview fails for another reason, for
example without a network, click **Try Again**.

If no input has an update, the page shows what the next rebuild does.

**Who Has It?** below the packages asks the binary caches for them. See
[Find a cache for what you build](binary-caches.md#find-a-cache-for-what-you-build).

A preview belongs to one [target](targets.md). After you switch to another one,
the page is empty and **Preview** starts a new one.

- Versions are only compared for the system this machine runs.
- A package that is already in the store is not listed, because Nix neither
  downloads nor builds it.
- Packages that go away are not listed. Nix only knows them after the build.
  **Generations → Compare** shows them afterwards.

## Update step by step

**Guided Update…** at the top takes you from the preview to the new system. It
stops at the first problem, and nothing touches the running system before you
click **Apply**.

![The steps of a guided update after the preview](images/inputs-guided.png)

1. The page previews the update, as **Preview** does.
2. Click **Update and Build**. This updates `flake.lock`, builds the new system
   and shows what it changes compared with the running one, as
   [Check Impact](applying.md#check-the-impact) does.
3. Click **Apply**. The new system starts with the
   [safety timer](applying.md#apply-with-a-safety-timer). If you do not keep it, the previous
   system comes back.
4. The updated `flake.lock` is committed on its own. This step is skipped when
   the automatic commit is off, the flake is not in a git repository or
   `flake.lock` has no changes to commit. The page says which one it was.

On a Mac the button is **Switch**, because there is no safety timer. The page
builds your configuration as it is in the flake. Staged changes are not part of
it, so apply them first or afterwards.

If a step fails, the page says so and the **Console** has the output. Then you
can:

- click **Undo the Update** to put the old `flake.lock` back. The app does that
  only if the file was not changed again since the update. Otherwise the page says
  that the file was not put back.
- change what the build complains about, then click **Start Over**. **Undo the
  Update** still goes back to the `flake.lock` from before the first try.
- click **Apply** again if the new system built but was not kept, for example
  because you did not answer in time. The page names a password that was
  cancelled, wrong or too late.

If you cancel while the new system is applied, parts of it can still run. The
**Console** shows how far it came. A built system that you did not apply can be
reached again with **Start Over** and **Update and Build**.

Switching to another host starts the guided update over, because the system was
built for the host before. **Undo the Update** is kept for another host of the
same flake.

While a step works, the page shows the newest line of the **Console** below the
steps. When the new system has another kernel, the end says that you have to
restart the computer to use it.

You can leave the page while it works. A message on the **Inputs** page says
that the update runs, waits, finished or failed, and **Show** opens it again.
Closing the app stops the update.

## Update your inputs

- To update one input, click **Update** in its row. Pinned inputs and inputs
  that follow another one have no **Update** button.
- To update everything, click **Update All** at the top. It shows how many
  inputs can be updated, for example "Update All (2)".

> **Note:** An update only changes `flake.lock`. Your system keeps running the
> old versions until you rebuild.

The update runs as your user, with the output in the **Console**. It runs
`nix flake update`, or `nix flake lock` when every input has a known newer
version (see
[Why updates use the newest known revision](#why-updates-use-the-newest-known-revision)).
**Cancel** stops it, for example when a download hangs. If the update fails,
the page shows an error that points you to the **Console** for details (see
[Troubleshooting](troubleshooting.md)).

If your user may not write `flake.lock` (for example in a root-owned
`/etc/nixos`), the new lock file is written to a temporary file first. The
helper then puts it in place and asks for your password. The polkit dialog
says "Authentication is required to save the updated flake.lock". On a Mac it
is the administrator dialog. The update itself never runs as root.

### Rebuilding after an update

When the update succeeds, the page says "flake.lock was updated. Rebuild to
start using the new versions." It offers two buttons:

- **Rebuild and Switch** builds the system and switches to it.
- **Build Only** builds the system without switching to it.

The buttons are gone after the next run, also when the guided update applied the
new versions. If no input had an update, the page says "There was nothing to
update. flake.lock is as before." and offers no rebuild.

A rebuild from here uses your configuration as it is. It does not write the
generated files. For a host of the other platform than this machine, the page
says to rebuild on the machine the host runs on and shows no buttons. If you
watched the update in the **Console**, the same buttons wait there once it
reports done.

### Why updates use the newest known revision

A plain `nix flake update` asks GitHub's API for the newest revision of a
branch. When that API's rate limit is reached, Nix prints "using cached
version", keeps the old revision and still reports success.

To avoid this, the update checks upstream again. It locks every input whose
newer revision it finds directly to that revision with `--override-input`. This
keeps the original reference, such as `github:NixOS/nixpkgs/nixos-unstable`, in
`flake.lock`.

This works for tarball inputs and for GitHub, GitLab and SourceHut inputs that
name only the repository and a branch. All other inputs are left to
`nix flake update`.

After the update the app compares `flake.lock` with what it expected. If an
input did not reach the new revision, the console says "Not updated: … Nix kept
its cached version". See
[An input was not updated](troubleshooting.md#an-input-was-not-updated).

### GitHub API rate limit

GitHub allows only a small number of anonymous API requests per hour. If your
updates keep hitting the limit, give Nix a GitHub access token in `nix.conf`. A
token without extra permissions is enough for public repositories:

```ini
access-tokens = github.com=ghp_yourtokenhere
```

Put it in a file only you can read, for example `~/.config/nix/nix.conf`. Do
not put it in your system configuration, because that ends up in the
world-readable Nix store.

## Add an input

**Add Input…** adds another flake to `flake.nix` and can import its modules. The
flake must be in a local folder.

> **Warning:** A module of another flake can change every part of your system,
> also what runs as root. Only add a flake whose authors you trust with that. To
> undo it, use **Remove Input…** and apply again.

![The modules and packages of a flake before it is added](images/add-input.png)

1. Choose one of the **Known Flakes**, or enter an address. A reference such as
   `github:owner/repo` or `git+https://…`, the address of a page on GitHub or
   GitLab and the address of a tarball all work.
2. Click **Read**. Nix downloads the flake and lists what it offers. This
   evaluates code of the flake (see
   [Foreign flakes](security.md#foreign-flakes)). **Cancel** stops it, and it
   gives up after two minutes. If one of its inputs is a folder of this machine
   or a server in your network, the flake is not evaluated and the page names the
   input.
3. Change the name of the input if you want another one.
4. Under **Use Your Own Inputs**, choose which of its inputs follow yours. For
   nixpkgs this is preselected.
5. Under **Modules to Import**, choose the modules. The list has the modules for
   the system of your host and those for Home Manager.
6. Click **Review…** and read the change of `flake.nix`.
7. Click **Change 1 File**. The app writes `flake.nix` and runs
   `nix flake lock`. If that fails, `flake.nix` gets its old content back and the
   **Console** has the reason.
8. The modules are staged. [Apply](applying.md) them on the **Changes** page.

An input that follows yours saves a second copy of nixpkgs. On the other hand,
the binary cache of the project no longer fits, and this machine builds the
packages of that flake.

Overlays and packages of the flake are only listed. To use them, add them to your
configuration yourself.

The change of `flake.nix` is not committed.

### Modules need the argument inputs

The generated file imports `inputs.<name>.nixosModules.<module>`, and modules for
Home Manager through `home-manager.sharedModules`. This only works when your
flake passes `inputs` to the modules of the host with `specialArgs`. The app
checks this for every host that imports the generated file. If one of them does
not, the modules are left out and the page shows the line to add:

```nix
outputs =
  { nixpkgs, ... }@inputs:
  {
    nixosConfigurations.alpha = nixpkgs.lib.nixosSystem {
      specialArgs = { inherit inputs; };
      modules = [ ./configuration.nix ];
    };
  };
```

For a home of its own the line is `extraSpecialArgs = { inherit inputs; };` in
`homeManagerConfiguration`, and the modules for Home Manager are imported directly.

Add the line, then click **Review…** again. `_module.args` is not enough. You
can also add the input without its modules and paste the import into one of your
files.

The modules are left out for the same reason if a host cannot be evaluated, if
Home Manager is not a system module of the host, or if the module is for another
system.

If `flake.nix` is written in a way the app does not edit, for example with
`inputs = import ./inputs.nix;`, nothing is changed. The page shows the lines to
paste, and **Open flake.nix** opens the file in your editor.

> **Note:** DrakeFlake 1.1.0 reads a generated file with such modules, but does
> not know them. It drops their imports the next time it saves the file. Remove
> the modules on the **Changes** page before you go back to that version.

## Remove an input

**Remove Input…** in a row shows the change first, like **Add Input…** does. The
lines of the input and its argument of `outputs` are removed from `flake.nix`.

If a file still uses the input, nothing is removed. The page names the file, and
**Open** next to it opens the file in your editor. Remove the use there first.
The generated file is an exception: the app removes the modules it imports from
the input in the same change.

The running system keeps what the modules set up until you rebuild. If your
configuration still sets an option of a removed module, the rebuild fails with
"The option … does not exist". Remove these settings as well.

## Packages pinned by DrakeFlake

Packages from [another channel](packages.md#take-a-package-from-another-channel)
or from a [pull request](pull-requests.md#use-a-package-before-it-arrives), and
modules of [nixos-hardware](maintenance.md#your-hardware), are pinned in the
generated file. They are not in `flake.lock`, so **Update All** does not move
them. The section **Pinned by DrakeFlake** below the inputs lists each source
with its revision, its date, its packages and your notes. It is hidden when
there are none.

- **Check for Updates** in this section compares each revision with the newest
  commit of the channel or pull request.
- **Update** downloads the newest commit and stages it. All packages from that
  source move together. If one of them does not exist there anymore, nothing is
  staged and the section names the package.
- **Remove** stages the removal of everything from that source.

A source with the tag **fixed revision** has no **Update**, because it was
entered as a commit. Both buttons only stage changes.
[Apply](applying.md) them on the **Changes** page. The app never checks these
sources by itself, and the tray does not report them.

## Update notifications in the tray

`drakeflake-tray` is a small separate program with a tray icon. It checks
your flake inputs for updates two minutes after it starts and then every six
hours. You can turn the check off or change the interval (see
[Choosing what the tray reports](#choosing-what-the-tray-reports)).

When updates are available, it changes its icon and shows a desktop
notification ("Flake updates available") naming the inputs. It notifies again
only when the list of updatable inputs changes. Only one tray runs per session.

If some inputs cannot be asked, for example because a server is down, the
updates found for them earlier stay in the list. The check fails when no input
answers, for example because the machine is offline.

On Linux the icon stays passive, so your tray may tuck it into its overflow
area. It asks for attention only when there is something to update or one of
the [reports about this machine](#reports-about-this-machine) needs you. To open
the app, click the icon.

### What the tray says

The tray sums up the last check in one line:

| Summary                                 | When                                                                       |
| --------------------------------------- | -------------------------------------------------------------------------- |
| "Checking for updates…"                 | A check is running.                                                        |
| "Could not check for updates: …"        | The check failed. The reason follows.                                      |
| "Updates available: …"                  | Inputs can be updated. They are named.                                     |
| "Your flake inputs are up to date."     | The last check found nothing to update.                                    |
| "Checks your flake inputs for updates." | No check has run since the tray started or since the check was turned off. |

On Linux the tooltip shows this summary followed by the reports about this
machine. On a Mac the tooltip shows "DrakeFlake: " and the summary.

### The tray menu

The menu starts with what the tray found. Choosing a line opens its page in
DrakeFlake, where you decide what to do. The tray itself changes nothing.

| Line                             | Opens                                                                 |
| -------------------------------- | --------------------------------------------------------------------- |
| An input that can be updated     | [Inputs](inputs.md)                                                   |
| A restart is needed              | [Generations](maintenance.md#generations)                             |
| Failed services                  | [Services](services.md)                                               |
| Low disk space                   | [Cleanup](maintenance.md#cleanup)                                     |
| Staged changes                   | [Changes](applying.md)                                                |
| A system changed elsewhere       | [Generations](maintenance.md#generations)                             |
| Old generations                  | [Cleanup](maintenance.md#cleanup)                                     |
| New vulnerabilities              | [Vulnerabilities](vulnerabilities.md)                                 |
| Settings to change               | [Upgrade Assistant](upgrade.md), with the target they belong to       |
| A pull request you can get       | [Pull Requests](pull-requests.md)                                     |
| New commits on the git remote    | [History](applying.md#fetch-and-pull), with the target they belong to |
| A node of a hive needs attention | [Fleet](fleet.md), with the [target](targets.md) the hive belongs to  |

If no target has the folder of the hive, a Fleet line only opens the window.

Several inputs, pull requests or nodes of one hive share a submenu with their
count, for example "3 input updates". There each input is listed with the age of
its locked version, such as "nixpkgs — locked 9 days ago". Choosing one opens the
changes since then in your browser (or the input's repository), and "Show in
DrakeFlake" opens the Inputs page.

Below follow:

- "Open DrakeFlake"
- "Go To": opens Changes, Inputs, Generations, Cleanup or the Console, and Fleet
  when the tray checks a hive
- "Open Target": the saved targets, when there is more than one
- "Specialisation": "Normal" and the
  [specialisations](maintenance.md#switch-to-a-specialisation) of the running
  system, when it has some (NixOS). Choosing one opens the dialog that asks
  before it switches
- "Check for Updates Now"
- "Quit"

All of them use the window that is already open and start DrakeFlake only when
there is none. With several windows, the one that was opened first answers. After
you close that one, the tray opens a new window although others are left. On
Wayland the desktop decides whether the window may come to the front. If it does
not, the window opens the page in the background. While the setup
assistant is open, the window keeps showing it.

### New commits on the git remote

With **Check the git remote at the same interval** on (see
[Settings](settings.md#update-notifications)), the tray runs `git fetch` for each
flake it checks. It notifies you when the fetch brought new commits, with their
number and the name of the remote branch. The same commits are not reported
twice. The line in the menu stays until you pull.

- The tray cannot ask for a password. The fetch only works when git needs none,
  for example with a public repository, a credential helper or a key in an SSH
  agent. Otherwise it fails and the reason is in the
  [log file](troubleshooting.md#the-log-file).
- An SSH agent with a security key can still ask for a touch or a PIN, because
  the agent asks and not git. Leave the check off in this case.
- The hooks of the repository do not run.
- Commits that you fetch yourself, in DrakeFlake or in a terminal, are not
  reported.

### Reports about this machine

Every minute the tray also looks at a few things on this machine and lists them
at the top of its menu:

- "Restart to finish the update (new kernel)": the system was switched to a new
  kernel, initrd or kernel modules, which only take effect after a restart
  (NixOS).
- "Failed services: …": system services that are in the failed state, for
  example after a switch (`systemctl --failed`, NixOS).
- "Low disk space: … free for Nix": less than 5 GiB, or less than a tenth of
  the disk, is free for the Nix store. Cleanup in the app frees space.
- "… changes staged in DrakeFlake, not applied": edits you made in the app and
  have not saved yet, for any system.
- "Generation 41 was started, the default is 42": an older generation than the
  default one runs after a restart (NixOS). See
  [When you started an older generation](maintenance.md#when-you-started-an-older-generation).
- "The system was changed outside DrakeFlake": another program switched the
  running system, for example an automatic upgrade. Your own `nixos-rebuild` in a
  terminal counts too. The line goes away once DrakeFlake has shown the new
  system, on the Overview or under Generations. The first report comes only after
  DrakeFlake was open once.
- "… old generations can be cleaned up": at least 10 system generations are older
  than 7 days and not among the newest 5. These are the defaults of the
  [Cleanup](maintenance.md#cleanup) page.

The first three change the icon and show a notification once when they appear
("Restart needed", "Services failed", "Low disk space"). A changed system shows
a notification ("The system was changed") and leaves the icon alone, and so does
an older generation ("An older generation was started"). Staged
changes and old generations are only listed. `--check-once` prints these lines too.

The tray can also check the nodes of your colmena hives. It is off by default,
see [Checks from the tray](fleet.md#checks-from-the-tray). Its findings follow
the reports in the menu and change the icon.

The tray also tells you when your next update brings a pull request you track,
see [Checks from the tray](pull-requests.md#checks-from-the-tray).

Two more checks run once a day. Both are off by default, because they take a few
minutes of CPU time. On Linux they run at the lowest CPU priority. Each shows a
notification for what is new and leaves the icon alone:

- [Vulnerabilities](vulnerabilities.md#checks-from-the-tray)
- [Upgrade Assistant](upgrade.md#checks-from-the-tray)

### Choosing what the tray reports

Open **Settings** → **Notifications** to decide what the tray does:

| Setting                                                                                | What it controls                                                                   |
| -------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------- |
| **Updates:** **Check the flake inputs at this interval:**                              | Whether the tray checks for updates, and how often in hours (1 to 168, default 6). |
| **Also report:** **A restart is needed for a new kernel**                              | The restart report.                                                                |
| **Also report:** **System services that failed**                                       | The failed services report.                                                        |
| **Also report:** **Little disk space left for Nix**                                    | The disk space report.                                                             |
| **Also report:** **Changes staged here and not applied**                               | The staged changes report.                                                         |
| **Also report:** **An older generation than the default one was started**              | The report about an older generation.                                              |
| **Also report:** **The system was changed outside DrakeFlake**                         | The report about a new system.                                                     |
| **Also report:** **Many old generations to clean up**                                  | The old generations report.                                                        |
| **Also report:** **New vulnerabilities, from one check a day**                         | The vulnerability scan (off by default).                                           |
| **Also report:** **Settings the newest inputs rename or remove, from one check a day** | The upgrade check (off by default).                                                |
| **Check this machine at this interval:**                                               | How often the tray checks this machine, in minutes (1 to 60, default 1).           |

The tray picks up changes within a minute. They are stored in the same settings
file as the rest, under `[tray]`:

```toml
[tray]
updates = true
check_hours = 6
health_minutes = 1
restart = true
failed_services = true
low_space = true
staged = true
older_start = true
new_generation = true
old_generations = true
vulnerabilities = false
upgrade = false
watch_flake = false
```

### Evaluating when the flake changes

The tray can keep the cached options and values of your flake up to date.
Turn on **Evaluate the flake in the background when its files change** in
[Settings](settings.md#update-notifications), or tick
**Evaluate in the background when the flake changes** in the setup assistant.
It is off by default.

With it on, the tray watches the folder of the flake. When files change and
stay quiet for 30 seconds, it compares the flake's content hash with the last
evaluation. Only a changed hash starts an evaluation. If the app evaluates the
flake at that moment, the tray waits until it is done. The evaluation writes the
same cache the app reads, so the app opens with current data.

On Linux the evaluation runs at the lowest CPU priority, so other programs get
the CPU first. It does not lower the disk priority, so a large evaluation can
still slow disk-heavy work. On a Mac it runs at the normal priority. Changes to
hidden files and folders and to `result` and `target` do not count. The tray
must be running (see [Starting the tray](#starting-the-tray)). The app shows
the result the next time it loads the flake (**Refresh** or a restart).

### Starting the tray

1. Open **Settings** → **Notifications** (**Tray icon:**, on a Mac
   **Menu bar icon:**).
2. Turn on **Start at login**. This writes an autostart entry
   (`~/.config/autostart/drakeflake-tray.desktop`). Turning it off removes it.
3. To start the tray right away, click **Start It Now**.

The tray checks every [target](targets.md) with **Tray checks** on. It only
works for a flake in a local folder.

### The tray on a Mac

On a Mac the tray is a menu bar icon, `drakeflake-tray-macos`, with the same
checks and menu (there the entry is "Check for Updates Now"). The differences:

- Clicking the icon opens its menu. To open the app, choose "Open
  DrakeFlake".
- The first line of the menu is the summary of the last check.
- The icon is always shown. It changes when something needs you.
- Notifications come through macOS's notification centre with a sound. They
  show as coming from Script Editor, because the app is not signed.
- **Start at login** writes a launch agent,
  `~/Library/LaunchAgents/org.dr460nf1r3.drakeflake.tray.plist`.

### Testing the check

To test the check from a terminal, run `drakeflake-tray --check-once` (on a Mac
`drakeflake-tray-macos --check-once`). It runs one check without starting the
tray, prints the result and exits:

| Output                 | Exit code | Meaning                                        |
| ---------------------- | --------- | ---------------------------------------------- |
| `up to date`           | 0         | Nothing to update.                             |
| `updates available: …` | 0         | The named inputs can be updated.               |
| `error: …`             | 1         | No input could be checked. The reason follows. |

The [reports about this machine](#reports-about-this-machine) follow on their
own lines.

With [Checks from the tray](fleet.md#checks-from-the-tray) on, one line per
finding follows for each hive, for example `fleet infra: beta: offline`, or
`fleet infra: 4 nodes, no problems`. If a hive could not be checked, the line
starts with `fleet infra: error:` and the exit code is 1.

## Related

- [Binary caches](binary-caches.md)
- [Pull Requests](pull-requests.md)
- [Reviewing and applying](applying.md)
- [Generations, cleanup and actions](maintenance.md)
- [Settings](settings.md)
