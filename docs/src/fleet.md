# Fleet

The **Fleet** page lists the nodes of a [colmena](https://colmena.cli.rs) hive.
It appears in the sidebar only when the loaded flake has a `colmenaHive`
output. For each node you see where colmena deploys it, the facts from its
`deployment` options and, once checked, what runs on it.

To read the status of a node, the app runs a read-only script on it with
`colmena exec`, over SSH. To deploy, it runs `colmena apply` after you confirm
the nodes and options in a sheet, see [Deploy](#deploy).

## Requirements

- The flake must have a `colmenaHive` output, as made by
  `colmena.lib.makeHive` (or `pkgs.colmena.makeHive`).
- The flake must be in a local folder. colmena cannot read the node list of a
  remote flake.
- colmena 0.6.0 or newer must be installed. By default the app runs the
  `colmena` it finds in your `PATH`. Set **colmena:** in
  [the Fleet settings](settings.md#fleet) to **The colmena input of the flake**
  to run the colmena of the flake's `colmena` input instead. The app builds it
  with `nix build` the first time it needs it, which can take a while, and
  again after `flake.nix` or `flake.lock` changed or you click
  [**Refresh**](#read-the-hive-again). To use any
  other binary, set `DRAKEFLAKE_COLMENA` to its path before you start the
  app. It wins over the setting.
- To read the status of a node, you must be able to log in to it with
  `ssh` without a password prompt, for example with a key in your SSH agent.
  The app never shows a password or passphrase prompt from a node.

The app reads the node list while it loads the flake, with
`colmena eval`. It keeps the result in its cache until the flake changes, so a
later start shows the list without running colmena again.

## The node list

The page shows the nodes as a table, one row for each node:

![The Fleet page with four nodes after a check](images/fleet.png)

| Column       | Shows                                                                                                                  |
| ------------ | ---------------------------------------------------------------------------------------------------------------------- |
| (box)        | whether the node is checked for a [deploy](#deploy)                                                                    |
| Node         | the node name, and **this machine** for the node whose name or `networking.hostName` matches this computer's host name |
| Target       | `user@host:port` from `deployment.targetHost`, `targetUser` and `targetPort`, or "local only"                          |
| Tags         | the tags from `deployment.tags`                                                                                        |
| Online       | **online**, **offline**, **check failed** or **not checked yet**                                                       |
| State        | the deploy progress, the result of the [health check](#health-check) and the state of the node, or **not NixOS**       |
| Failed Units | the number of failed systemd units                                                                                     |
| In Sync      | the result of [Compare with Flake](#compare-with-the-flake)                                                            |
| Test Live    | **live** when the node runs a test deploy                                                                              |
| Reboot       | **needed** when the running kernel differs from the booted one                                                         |
| Commit       | the flake commit the node runs, compared with the flake                                                                |
| Kernel       | the running kernel                                                                                                     |
| Last Deploy  | the time of the last deploy                                                                                            |
| Uptime       | the time since the last boot                                                                                           |
| nixpkgs      | the nixpkgs revision, compared with `flake.lock`                                                                       |
| Disk         | the free space of `/` and `/nix`                                                                                       |
| Last Checked | the time of the last status check                                                                                      |

A `networking.hostName` that several nodes share, such as the default `nixos`, marks
no node as this machine.

The last column holds the buttons of the row, from right to left: open a
terminal on the node (see [Open a terminal](#open-a-terminal)), check the node
again, and [Roll Back…](#roll-back) when the app has a record for the node. The
check and terminal buttons keep their place in every row, and the column is only
as wide as the buttons that some row shows. While a check reads the node, a busy
mark takes the place of the check button.

The table always fits the width of the page and never scrolls sideways. It
shows as many columns as fit at their full width and hides the rest, in this
order of importance: Node, Online, State, In Sync, Failed Units, Reboot, Test
Live, Target, Last Deploy, Tags, Commit, Kernel, Uptime, nixpkgs, Disk, Last
Checked. The first column in this order that does not fit hides every column
after it, even a narrow one. A column without a value in any row is hidden too,
for example Kernel before the first check. The box, Node, Online and the buttons
always show. A wider window, or a closed sidebar, brings back the columns that
did not fit. The [row details](#row-details) list the values of the hidden
columns, so nothing is lost.

A cell with a dimmed dash has no value, for example before the first check
or while the node is offline. "no" means the node answered and the answer is
no. A text too long for its column ends with "…". Hover over it to read all of
it.

A node with `targetHost = null` says "local only". colmena can only deploy it
with `colmena apply-local` on the node itself.

A node whose deployment options do not evaluate, for example because a value
throws or has no definition, keeps its row. Its State cell says "does not
evaluate", the [row details](#row-details) show Nix's error message, and the
other nodes still list. Fix the node in the hive, then click
**Refresh**. The app reads the error messages of at most eight such nodes.

Some errors, for example a missing attribute, stop the evaluation of the whole
hive. The app then evaluates the nodes in smaller and smaller groups until each
failing node stands alone. It stops after 32 groups or 6 minutes. A node that
it did not reach by then says "Not evaluated: too many other nodes of this hive
fail."

The line above the table counts the nodes and names the colmena version, for
example "3 nodes · colmena 0.6.0".

While colmena reads the node list, during a load or after **Refresh**, the
page shows a loading message. With rows already on the page, a line above them
says that the hive is read again, and the rows stay until the new list arrives.

### Sort the table

Click a column title to sort by that column. A second click reverses the
order. The State column sorts by severity, from running to does not evaluate.
Times sort by time, the disk column by the smaller free space of `/` and
`/nix`. Rows without a value go last in both directions. The order stays when
the status changes or the hive is read again. A hidden column has no title to
click. When the window gets too narrow for the column you sorted by, the order
stays and no title shows the sort arrow.

### Row details

Click a row, or press Space or Enter on it, to open its details below it.
Click it again to close them. A click on the box, a button or a tag of the row
does not open the details. Several rows can be open at once. **Expand All** in
the toolbar opens every row, and **Collapse All** closes them. The open rows
stay open while the status changes, the order changes or a filter hides them,
but not after a restart.

![The open details of the node alpha](images/fleet-details.png)

The details show:

- the full error of a node that does not evaluate, of the last deploy and of
  [Compare with the flake](#compare-with-the-flake)
- the reasons of the health check and the note when the app has no
  [roll back record](#roll-back-record)
- the names of the failed units
- the last `ssh` message of an offline node
- the system, for example `x86_64-linux`, and "builds on the node" when
  `deployment.buildOnTarget` is set
- the names in `deployment.keys` and the disks in `disko.devices.disk`
- the store path a roll back returns to, as text. The **Roll Back…** button
  itself is only in the last column of the row.
- how many commits the node is behind the flake and the newest of them, see
  [Node status](#node-status)
- the value of every column of the table with its title, for example
  "Kernel: 6.12.8". The values flow into as many columns as the width of the
  window holds. Commit and nixpkgs say in words what the cell only colours,
  for example "Commit: 0a1b2c3d4e5f, differs from the flake". A click on a tag
  there shows only the nodes with that tag.
- **Show Log of** for each failed unit, see below
- why the last terminal or log did not start

### Unit logs

The details of an online node with failed units have one **Show Log of
_unit_** button per unit. It runs this command on the node through
`colmena exec`:

```sh
journalctl -u unit -n 50 --no-pager -o short-iso
```

The number of lines is the setting [Unit log](settings.md#fleet) (10 to 1000,
default 50). The log appears below the buttons as plain text. **Copy** puts it
on the clipboard, and **Refresh** reads it again. The app keeps the last 256 KiB
of a log and says so when it cut one. Only the last log you asked for is shown.

The app only sends unit names made of the characters systemd allows in a unit
name, and it quotes every word of the command.

The log is read as the SSH login user of the node. If that user may not read
the system journal, the details say so. The app never retries with `sudo`. To
let a non-root deploy user read the journal, add it to the `systemd-journal`
group on the node:

```nix
users.users.deploy.extraGroups = [ "systemd-journal" ];
```

This grants read access to the journal only, not root rights.

### Open a terminal

The terminal button in the last column of a row starts a terminal that logs in
to the node with `ssh`. It is offered for every node with a target host, except
this machine. The command uses the values of the hive only:

```sh
ssh -l targetUser -p targetPort -- targetHost
```

The app adds `-F file` when `SSH_CONFIG_FILE` is set in its environment. It
refuses a target host that starts with `-` or holds characters other than
letters, digits, `.`, `-`, `_`, `:`, `[` and `]`, a user name that is not a
plain Unix name and a port outside 1 to 65535. A refused click opens the
details of the row, which then say why no terminal opened. The terminal stays
open after `ssh` ends, until you press Enter.

The app picks the terminal the same way as for
[Try it](packages.md#try-a-package-without-installing-it). Set `DRAKEFLAKE_TERMINAL` to use another
one, see [Environment variables](settings.md#environment-variables).

## Find a node

- To filter by name or tag, type into **Filter nodes by name or ta**.
- To show only the nodes with one tag, click that tag in a row. The tag then
  appears next to the filter. Click the button beside it to show nodes with any
  tag again.

If nothing matches, the page says **No node matches**.

## Node status

A check fills these columns of a node:

- **Online**: **online**, **offline** or **check failed**. **check failed**
  means the node answered but the script did not run, for example because
  `sudo` refused (see [Nodes with another user](#nodes-with-another-user)).
- **State**: the state from `systemctl is-system-running`, such as `running`
  or `degraded`
- **Test Live**: **live** when the running system is not the boot default, as
  after `colmena apply test`. A reboot returns to the boot default.
- **Reboot**: **needed** when the running kernel, initrd or kernel modules
  differ from the booted ones
- **Failed Units**, **Kernel**, **Uptime**, **Disk**, and **Last Deploy**,
  the age of `/nix/var/nix/profiles/system`
- **Commit** and **nixpkgs**, which compare the node with the flake

The comparisons, as the row details word them:

- Commit **matches the flake** or **…, differs from the flake** compares
  `configurationRevision` from `nixos-version --json` with the commit checked
  out in the flake folder. **matches, built from uncommitted changes**
  means the commits match, but the node runs a build of a dirty tree, or the
  flake folder has changes now.
- Commit **not recorded** means the node's system does not know its commit.
  The app never adds this for you. To record it, set the revision in the
  configuration of every node:

  ```nix
  system.configurationRevision = self.rev or self.dirtyRev or null;
  ```

  `self` is the flake's own input. Pass it to the modules, for example with
  `specialArgs`.

  With the revision recorded, the row details also list the commits between
  the node and the checked out one. The commit of the node must exist in the
  local repository. After a rebase or in a shallow clone it can be missing,
  and the list then stays empty.

- nixpkgs **matches the lock** or **…, differs from the lock** compares
  the node's nixpkgs revision with the `nixpkgs` input in `flake.lock`.

A node without a `targetHost` has no status, unless it is this machine. The
app reads the status of this machine by running the same script locally,
without colmena and without SSH. A node that does not evaluate is not checked.

The app keeps the status in memory only. After a restart, the page shows no
status until the first check. Switching to another flake or host drops it.

### Check now

- To check all nodes, click **Check All Nodes** in the toolbar.
- To check one node, click the first button at the right of its row
  (**Check _node_ again**).

A check reads every node at once. Each node gets the time set in **Wait per
node:** (default 10 seconds) to answer, so one offline node does not hold up
the others. While a check runs, the buttons are disabled, the status bar says
how many nodes it reads. A node that starts to answer but does not finish within
about two more minutes shows **check failed**, and the other nodes keep their
answers. While the check runs, each of the rows shows **checking…** next to
its last status. The last status stays until the new one arrives, and its time
says how old it is. A row that was never checked shows **not checked yet**.
The checks before and after a deploy and after a roll back show the same way.
The app does not start a check while a rebuild or another operation runs, and
the check buttons are disabled during a deploy, a roll back and an install.

If the check cannot run at all, for example because colmena fails to evaluate
the hive, a message above the list says why.

### Background checks

The app also checks in the background, every 5 minutes by default. **Status
checks:** in [the Fleet settings](settings.md#fleet) decides when:

| Setting                           | Checks run                                                                                     |
| --------------------------------- | ---------------------------------------------------------------------------------------------- |
| Only when asked                   | never, only **Check All Nodes** and the button of a row                                        |
| While the Fleet page is open      | while the page is open, at once when you open it and the last check is older than the interval |
| While DrakeFlake runs (default)   | from the moment the node list is ready, while the app runs                                     |
| While DrakeFlake or the tray runs | as the default, and [from the tray](#checks-from-the-tray) for the hives you choose            |

**Check All Nodes** and the button of a row restart the interval. The Console gets a
line such as `Fleet: beta is offline` only when a node changes from one state
to another, not on every check.

### Checks from the tray

`drakeflake-tray` can check your nodes while DrakeFlake is closed. This needs
two settings in [the Fleet settings](settings.md#fleet):

1. Set **Status checks:** to **While DrakeFlake or the tray runs**.
2. Load the hive and turn on **Check the loaded hive from the tray**. The
   switch belongs to the flake folder, so each hive has its own.

The tray must be running, see
[Starting the tray](inputs.md#starting-the-tray). It checks all chosen hives
one after the other, for the first time two minutes after it starts and then
at the interval of **Status checks:**. It cannot check a hive that DrakeFlake
has never read. In that case it says "The tray checks this hive after
DrakeFlake has read it once."

It notifies you, for example with "Fleet infra: 1 node needs attention", when
a node:

- goes offline, or its status check fails
- is degraded or has failed units
- no longer evaluates
- is out of sync with the flake

The tray does not run [Compare with the flake](#compare-with-the-flake), since
that can build. It reports a node as out of sync only while the result of your
last comparison still fits the flake. After an edit, compare again. A node
with **no changes** is no finding.

Each finding is notified once. The tray menu lists the findings until a later
check no longer has them. When the check of a hive fails as a whole, for
example because colmena is missing, the tray notifies you with the reason and
keeps the last known findings. The first check after a restart of the tray
notifies you about everything it finds, including what it reported before.

While DrakeFlake deploys, rolls back or installs a node, the tray skips its
check, because a node that restarts would look offline.

### The sidebar count

After a check, the **Fleet** entry in the sidebar shows how many nodes need
attention, for example **Fleet (2)**. It counts nodes that are offline, whose
check failed, that are degraded, that run a test deploy, that need a reboot or
that are out of sync with the flake (see
[Compare with the flake](#compare-with-the-flake)). Before the first check and
while every node is fine, the entry has no count.

### Nodes with another user

The simplest setup is colmena's default: leave `deployment.targetUser` at
`root` and allow root logins by key only on the node:

```nix
services.openssh.settings = {
  PermitRootLogin = "prohibit-password";
  PasswordAuthentication = false;
};
```

Then no `sudo` is involved, and a key holder can do nothing on the node that
the root key did not already allow.

When `deployment.targetUser` is another user, colmena runs every command
through `deployment.privilegeEscalationCommand`, by default `sudo -H --`. It
closes stdin, so `sudo` cannot ask for a password. That user must be able to
become root without a password. Anyone with its SSH key can then run anything
as root, the same as with a root key. If you still want a non-root user:

- make it a dedicated deploy user, not your login account
- allow it to log in by key only
- give the password-less `sudo` rule to that one user, never to `wheel`

A rule limited to single commands does not work here. colmena passes its own
command lines (`sh -c …`, `nix-env`, the activation script), and a list of
them does not hold across colmena versions.

If `sudo` asks for a password, the node shows **check failed** and the line
"sudo on this node asks for a password, which colmena cannot answer." colmena
cannot deploy to such a node either.

### SSH and host keys

colmena runs `ssh` with `StrictHostKeyChecking=accept-new`. The first check of
a node trusts its host key and adds it to `~/.ssh/known_hosts`. A later
changed key fails the check with `Host key verification failed.` See
[Privacy and security](security.md#fleet-status-checks).

For the check, the app writes `fleet-ssh.conf` to `$XDG_RUNTIME_DIR` and
passes it to colmena in `SSH_CONFIG_FILE`. It sets `ConnectTimeout` to the
wait per node and includes your own `SSH_CONFIG_FILE`, or `~/.ssh/config` and
`/etc/ssh/ssh_config`, so your host aliases and keys still apply.

## Compare with the flake

Click **Compare with Flake** in the toolbar to find out whether each node runs
the system that the flake builds for it. The app evaluates
`config.system.build.toplevel` of every node with `colmena eval` and compares
the out path with `/run/current-system` from the last status check. Each row
then gets one of these tags:

- **in sync with the flake**: the node runs the system of the flake.
- **out of sync with the flake**: the node runs another system, for example
  because you changed the hive and did not deploy yet, or because a test
  deploy is live.
- **no changes**: the node is behind, but none of the missing commits changes
  its system. Only the recorded commit differs, so it needs no deploy.
- **system does not evaluate**: Nix fails on the system of this node. Nix's
  message shows below the tags. The other nodes are compared as usual.

A node that is offline, not checked yet or has no `targetHost` gets no tag,
since the app does not know what it runs. The result of the comparison stays,
so the next check of such a node adds its tag.

A flake that sets `system.configurationRevision` gives every node a new store
path with each commit, also when the commit only touches another node. For
nodes that are behind, the app therefore evaluates the system a second time
without the recorded commit, once from the flake folder and once from each
commit that such nodes run. This makes the comparison slower when the nodes
run many different commits. If one of these evaluations fails, the node stays
**out of sync with the flake**.

**Select Out of Sync** in the toolbar checks the box of every node that is out
of sync and can be deployed. Nodes with **no changes** are left out.

The evaluation can take minutes. If the hive imports from derivations
(import-from-derivation), Nix builds those derivations first or fetches them
from a binary cache. While the comparison runs, the button reads
**Comparing…**. Click **Cancel Comparison** to stop it.
[**Refresh**](#read-the-hive-again) stops it too. The Console shows a line
when the comparison starts, the output of colmena and Nix while it runs,
including the build log of import-from-derivation, one line for each node
whose system does not evaluate and a summary at the end.

If one of those derivations fails to build, Nix stops the whole evaluation.
The app then evaluates each node on its own, which costs one `colmena eval`
per node, so that one broken node does not hide the result of the others. An
evaluation of one node may take 15 minutes. After the third one that runs out
of time the comparison stops with an error.

The app never compares on its own. Background checks, **Check All Nodes** and the
button of a row read only what the nodes run. A comparison counts towards
[the sidebar count](#the-sidebar-count) through the nodes that are out of
sync.

The app keeps the result in its cache until the flake changes. After a
restart or **Refresh**, the tags come back without a new evaluation. An
edit to the flake or an input update drops the result, and the rows have no
tag until you click **Compare with Flake** again. If colmena cannot evaluate
the hive at all, a message above the list says why, and the last result
stays.

## Deploy

> **Warning:** A deploy with the goal **Switch** or **Test** activates the new
> system on the node at once, and **Boot** makes it the default for the next
> boot. To undo it, use [Roll back](#roll-back) on the node's row. That works
> only for a node whose state the app could read right before the deploy.
> For any other node, deploy the previous state of the flake again, or switch
> the node to its previous generation on the node itself.

To deploy, check the box at the start of each node row you want, then click
**Deploy…** in the toolbar. With no box checked, the sheet offers every node that
was not offline at the last check, and names the ones it leaves out.

![The deploy sheet for one node](images/fleet-deploy.png)

The sheet shows:

- the nodes it deploys, a warning with the ones that were offline at the last
  check, and each node it leaves out with the
  reason,
- the [deploy options](#deploy-options) of the whole deploy,
- each node with the options that apply to it, see
  [Options per node](#options-per-node),
- the full command line that will run, one line for each colmena run, which
  follows every change to the options.

Nothing runs until you click **Deploy 1 Node** (or **Deploy 2 Nodes** and so
on). Pressing Enter in a field of the sheet does not deploy. To see first what
the deploy would change on each node, click
[Review changes](#review-changes).

The sheet opens with the options last used for this flake. For an option this
flake has no saved value for, it uses [the Fleet settings](settings.md#fleet).
The app saves the options of the sheet when a deploy starts, and when you
close the sheet after changing them. It keeps them for each flake folder
apart, so a node never gets the options of a same-named node of another flake.
To change the defaults of every flake, use
[the Fleet settings](settings.md#fleet).

The sheet leaves these nodes out, and their boxes cannot be checked. When a
checked node turns into one of them, its box stays checked until you uncheck it:

- a node that does not evaluate,
- the node that is this machine. Use **Apply** for it, see
  [Reviewing and applying](applying.md#applying), so the app's own elevation
  and checks apply,
- a node without `targetHost` ("local only"),
- a node whose name colmena cannot select with `--on`, for example a name with
  a space or a glob character.

The app always passes `--on` with the exact node names, `--color never` and
`--verbose`, so a hive with `meta.allowApplyAll = false` deploys as well.

### Unsaved changes

colmena evaluates the flake as it is on disk. While DrakeFlake holds unsaved
changes, the sheet says how many and **Deploy** and **Review Changes** stay
disabled. Write them with **Save only**, or drop them with **Discard All**, see
[Applying](applying.md#applying).

### Review changes

**Review Changes** in the sheet shows what the deploy would change on each
node before anything reaches it. It runs the deploy's colmena runs with the
goal **Build**, so every node builds where it would build for the deploy, and
then reads the system each node runs. For a node built on this machine it
runs:

```sh
nix store diff-closures running-system built-system
```

The sheet lists the output for each node as plain text, for example
`nginx: 1.26.2 → 1.27.3, +120.4 KiB`, and shows at most 400 lines of a node.
A node can also show:

| Result                                          | Meaning                                                                                              |
| ----------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| no change                                       | the node already runs the built system                                                               |
| the system changes, but no package version does | the systems differ, for example in a configuration file, and `nix store diff-closures` lists nothing |
| not comparable                                  | the two systems could not be compared, and the row says why                                          |
| build failed                                    | the build of the node failed, so a deploy would fail on it too                                       |
| not built                                       | the review stopped before this node, after a failed run or a cancel                                  |

For a node built on this machine, both systems must be in the store of this
machine. If the running system was never built or copied here, for example
because the node was last deployed from another machine, the row says "not
comparable".

A node that builds on itself (**Build on** set to **The node**, or
`deployment.buildOnTarget`) keeps its system in its own store. For such a node
the same command runs on the node through `colmena exec`, as the
`deployment.targetUser` of the node. It only reads the two systems. If it
fails, the row shows the last error, for example when the node went offline
after its build. A target user other than `root` needs `sudo` without a
password here too, see [Nodes with another user](#nodes-with-another-user).

The review also checks each node that is built on this machine:

| Line                                           | Meaning                                                                               |
| ---------------------------------------------- | ------------------------------------------------------------------------------------- |
| The new system does not fit                    | `/nix` on the node has less free space than the new store paths need                  |
| The new system leaves little space             | less than 1 GiB stays free                                                            |
| The new kernel does not fit                    | `/boot` has less free space than the new kernel and initrd need                       |
| The new kernel runs only after a reboot        | the kernel, initrd or kernel modules differ from the booted ones                      |
| The container … mounts …, which does not exist | a `bindMounts` source of a NixOS container is missing on the node, so it cannot start |

With **Review also lists the units that restart** on, the app then runs
`colmena apply dry-activate` for each node with the goal **Switch**, **Test** or
**Dry activate**. This copies the new system to the node, but activates nothing
and uploads no keys. NixOS answers with the units it would stop, restart, reload
and start. Three lines stand out:

- **Can cut your connection**: SSH, firewall, network, Tailscale and WireGuard
  units that stop or restart.
- **Containers that go down**: NixOS containers that stop or restart.
- **Changed, but keeps running as it is**: units with a new version that NixOS
  does not restart, for example because of `restartIfChanged = false`. Restart
  them yourself or reboot.

When the dry activation of a node fails, nodes whose dry activation did not run
because of it show "not checked" for the units.

A node without enough space gets no copy. Without the switch, the review copies
nothing. No finding blocks the deploy.

The review writes no [roll back record](#roll-back-record) and leaves the state
tags of the rows alone. While it runs, it holds the operation slot, **Deploy**
is disabled, and the button reads **Stop the Review**. Closing the sheet also
stops it. Nodes with the goal **Upload keys** build nothing and are not listed.

The review belongs to the deploy it was made for. When you change the nodes or
an option afterwards, the sheet says that the review no longer fits. Click
**Review Changes** again to see the changes of the deploy as it is now.

### While it runs

The deploy runs like an apply: it holds the one operation slot, and the Console
shows the full output of colmena. The State column of each deployed row shows
a tag with the state of its node:

| Tag                 | colmena is                                          |
| ------------------- | --------------------------------------------------- |
| deploy waiting      | not working on this node yet                        |
| evaluating          | evaluating the node, often together with others     |
| building            | building the system, on this machine or on the node |
| copying to the node | copying the system closure                          |
| uploading keys      | uploading `deployment.keys`                         |
| activating          | switching the node to the new system                |
| rebooting           | rebooting the node and waiting until it is back     |
| deployed            | done with this node                                 |
| built               | done, after the goal **Build**                      |
| dry activation done | done, after the goal **Dry activate**               |
| keys uploaded       | done, after the goal **Upload keys**                |
| deploy failed       | stopped on this node. colmena's reason shows below  |
| deploy stopped      | not done when the run ended or was cancelled        |
| not started         | never started, the row says why                     |

After the goal **Push** the tag stays at "copied to the node".

The exit code of colmena decides the result. A banner above the list says
whether the deploy finished on every node, failed or was cancelled. A deploy
whose nodes need different [options per node](#options-per-node) runs colmena
once for each set of options, one run after the other. The Console shows the
command line of each run before its output. When a run fails or you cancel the
deploy, the later runs do not start and their nodes show "not started".

To stop a deploy, click **Cancel** on the Console page. A node that was activating
at that moment can be left half switched: some services run the new
configuration, others the old one. Check its status, then deploy it
again or [roll it back](#roll-back).

Before colmena starts, a deploy with the goal **Switch**, **Boot** or **Test**
checks the status of the selected nodes and writes the
[roll back record](#roll-back-record) of each node that answers. After the
run, the app checks the status of the deployed nodes again, which for
**Switch**, **Test** and a **Boot** with
[Reboot after the deploy](#reboot-after-the-deploy) is the
[health check](#health-check). If you clicked
**Compare with Flake** since the flake loaded, it compares again, so the in
sync tags show the new state.

### Deploy options

The sheet shows the goal and the options you need most. **More Options** unfolds
the others. If some of them differ from colmena's own defaults, the button says
how many, for example "More Options (2 Changed)".

| Option                      | colmena flag                                  | Default              |
| --------------------------- | --------------------------------------------- | -------------------- |
| Goal                        | the last word of the command                  | Switch               |
| Nodes at once               | `--parallel <n>`                              | 10. 0 means no limit |
| Nodes per wave              | none, see [Waves](#waves)                     | all nodes            |
| Deploy first                | none, see [Waves](#waves)                     | no node              |
| Safety timer                | none, see [Safety timer](#safety-timer)       | off                  |
| Evaluate at once            | `--eval-node-limit <n>`                       | automatic            |
| Build on                    | `--build-on-target` or `--no-build-on-target` | as each node sets it |
| Evaluation                  | `--evaluator streaming`                       | in chunks            |
| Upload keys                 | `--no-keys` when off                          | on                   |
| Use substitutes on the node | `--no-substitute` when off                    | on                   |
| Compress the copy           | `--no-gzip` when off                          | on                   |
| Keep the build result       | `--keep-result`                               | off                  |
| Replace unknown profiles    | `--force-replace-unknown-profiles`            | off                  |
| Reboot after the deploy     | `--reboot`                                    | off                  |
| Show trace                  | `--show-trace`                                | off                  |
| Impure evaluation           | `--impure`                                    | off                  |
| Nix options                 | `--nix-option <name> <value>` for each row    | none                 |

The goals:

- **Switch**: activate the new system now and make it the boot default.
- **Boot**: make it the boot default. The node runs it after its next reboot.
- **Test**: activate it now without changing the boot default. A reboot
  returns to the old system, and the row shows the tag "test deploy live"
  after the next check.
- **Dry activate**: show on the node what activation would change, without
  changing anything.
- **Push**: build and copy the system to the node, without activating it.
- **Build**: build the system only. Nothing reaches the node.
- **Upload keys**: upload the files of `deployment.keys` and nothing else. No
  system is built, copied or activated, so there is no roll back record and no
  health check. Use it after you changed a key file outside the flake. A node
  whose hive lists no keys gets nothing. With this goal **Upload keys** is
  always on, and the other per-node options do not apply, because colmena
  refuses `--no-keys` together with it.

**Build on** set to **Every node** builds each system on its node, which
helps when this machine cannot build for the node's system. **This machine**
overrides `deployment.buildOnTarget` of every node. To build only some nodes
elsewhere, see [Options per node](#options-per-node).

### Waves

By default colmena deploys every node in one run. **Nodes per wave** splits the
deploy into groups of that size, in the order of the node list. The nodes
checked under **Deploy first** make a wave of their own before all others. The
sheet lists the waves, for example `alpha → beta, gamma`.

After each wave the app runs the [health check](#health-check) on its nodes. The
next wave starts only when all of them are healthy. Otherwise the deploy fails,
and the nodes of the later waves show "not started". They keep the system they
run. The nodes of the finished waves keep the new one, and each can be
[rolled back](#roll-back).

The goals **Build**, **Push**, **Dry activate**, **Upload keys** and **Boot**
without a reboot have no health check. With them, only a failed colmena run stops
the later waves. **Review Changes** builds all nodes at once.

colmena evaluates the hive again for each wave, so a deploy in many waves takes
longer. **Nodes at once** still limits how many nodes of a wave colmena deploys at
the same time.

### Safety timer

With **Safety timer**, a node goes back to its previous system by itself when the
new one breaks its network, SSH or services. It works with the goal **Switch** and
without a reboot. The sheet names the nodes it covers.

The deploy of a wave then has these steps:

1. `colmena apply dry-activate` builds the system, copies it to the node and runs
   the pre-switch checks of NixOS. If a node of the wave fails here, no node with a
   safety timer in this wave is activated.
2. `colmena apply upload-keys` uploads the keys. Keys with
   `uploadAt = "post-activation"` arrive before the activation too, because
   colmena uploads all keys in one step.
3. A script starts the unit `drakeflake-guard.service` on the node. It activates
   the system like the goal **Test**, so the boot default stays the old one.
4. The app runs the [health check](#health-check) over a new SSH connection.
5. A healthy node gets the answer to keep the system. Only then does it become the
   boot default. Any other node activates its previous system again, and its row
   shows "deploy failed" with the reason.

A node that gets no answer goes back by itself. It waits for the time of
[Wait after a deploy](settings.md#fleet) plus two minutes. When the wave has several
nodes with a timer, it is two minutes more for each started group of four nodes, so
ten minutes more for 20 nodes. The time counts from the end of the
activation, so a node that has lost its network is back after about four minutes
with the default settings. The same happens when you cancel the deploy, close the
app or lose the connection yourself. A node that hangs or restarts boots the
old system, because the boot default never changed.

An activation may take up to 10 minutes. The script needs root on the node, see
[Nodes with another user](#nodes-with-another-user). Going back restores the
system, not the data: a database that a new version has migrated stays migrated.

To read what the unit did, open `/run/drakeflake-guard` on the node. It holds the
output of the activation in `activated.log`, with the exit code of an activation
that failed, and of the way back in `returned.log`.

### Reboot after the deploy

**Reboot after the deploy** passes `--reboot`, so colmena reboots each node
after its activation and waits until the node is back. It works with the goals
**Switch** and **Boot** only, because the other goals leave nothing that
survives a reboot. Turning it on with another goal sets the goal to **Boot**,
and picking another goal turns it off. A **Boot** with a reboot runs the new
system right away, without the activation of a **Switch** on the running
system.

While the option is on, the sheet shows a warning that names the nodes that
reboot. A node is down until it has booted again. colmena waits for each
reboot without a time limit, so a node that does not come back holds the
deploy until you cancel it, and it needs someone at its console. The row shows
"rebooting" from the reboot until colmena sees the node again.

The [health check](#health-check) runs after the reboot and waits up to twice
the usual time, because the node first has to boot.

A Nix option name may hold only letters, digits and dashes, and its value must
not start with a dash, so that it cannot read as another flag. The sheet says
so and keeps **Deploy** disabled until you fix the row. A row with an empty
name and value is ignored.

### Options per node

colmena applies some options to each node on its own: the goal, **Build on**,
**Upload keys**, **Use substitutes on the node**, **Compress the copy**,
**Replace unknown profiles** and **Reboot after the deploy**. The sheet lists each node it deploys with a short
summary of these options, for example `switch · built here`. A node uses the
options of the whole deploy unless it has its own, which the tag "own options"
marks.

To give a node its own options, click **Change** on its line and pick them.
**Build on** offers:

- **As the node sets it**: what `deployment.buildOnTarget` of the node says.
  The entry names the place that results.
- **This machine**: build here, also when the hive builds the node on itself.
- **The node**: build on the node, which helps for a node of another system,
  for example an `aarch64-linux` node deployed from an `x86_64-linux` machine.

**Reset** drops the node's own options, so it follows the options of the whole
deploy again. A change of the options of the whole deploy does not change a
node with its own options.

Nodes with the same options share one colmena run. With different options, the
deploy runs colmena once for each set, and the sheet says how many runs start.
The runs that build on this machine go first, then the others in the order of
their first node name. The status is read and the
[roll back record](#roll-back-record) is written once before the first run,
and the [health check](#health-check) runs once after the last.

The app keeps the options of each node for the flake folder of the hive, also
for a node that the hive no longer has. The lasting place for where a node
builds is `deployment.buildOnTarget` in the hive. The choice in the sheet
applies only to deploys from DrakeFlake.

A node can upload only its keys while the others deploy a new system: give it
the goal **Upload keys** of its own, and it gets a run of its own.

In the same way, one node can reboot while the others only switch. Its line
then ends in "reboots", for example `boot · built here · reboots`.

## Health check

After a deploy with the goal **Switch** or **Test**, or with **Boot** and
[Reboot after the deploy](#reboot-after-the-deploy), every node that colmena
reports as deployed gets a health check. The app compares the node's status
with the status it read right before the deploy. A node is not healthy when:

- it does not answer,
- its status cannot be read,
- it runs another system than the one the deploy built. Activation failed, or
  the node went back by itself,
- its state went from `running` to `degraded` or `maintenance`,
- it has failed units that were not failed before the deploy.

A node that does not answer, cannot be read or is still `starting` is checked
again every 5 seconds until the wait after a deploy runs out. The default is
120 seconds, see [Wait after a deploy](settings.md#fleet). After a reboot the
wait is twice as long. Every other reason
counts at the first check. A node without a status from before the deploy is
judged on its own: a `degraded` state and every failed unit count.

The check stops when you cancel the deploy or when the flake is loaded again. A new
load does not stop the check of nodes with a safety timer, because a node without a
result goes back.
A node it still waited for then gets no result, and the Console names it.

The row shows **healthy after the deploy** or **not healthy after the
deploy** with each reason below it, and the banner above the list counts the
nodes that are not healthy. The health check only reads. A node goes back by
itself only with the [safety timer](#safety-timer).

## Roll back

### Roll back record

Right before a deploy with the goal **Switch**, **Boot** or **Test**, the app
records for each selected node the system it runs, its boot default, the goal
and the time. The records live in `~/.local/state/drakeflake/fleet/rollback.json`,
one per flake folder and node. A new deploy of the node replaces its record,
and a successful roll back or [install](#install-nixos-on-a-node) removes it.
A node keeps the record from before if the deploy never reached it, failed before
the activation, or if the [safety timer](#safety-timer) sent it back, since it
still runs the same system.

A node that does not answer before the deploy gets no record. Its row says
"No roll back record: the state of this node could not be read before the
deploy." colmena still deploys it. If an earlier deploy left a record, it stays, and
the row and the roll back sheet say that it is from an earlier deploy. Going back
to it can skip the system that ran in between.

If the app cannot write the record, nothing is deployed and the Console says
why. If the file exists but cannot be read, every deploy that records stops
with a message naming the file. Move the file away to deploy again. This drops
the records of every node.

### Rolling a node back

A row offers **Roll Back…** while a record from this app's deploy exists for
the node. It does not matter whether the health check passed. A node deployed
with plain colmena, or whose record was removed, has no **Roll Back…**. Undo
such a deploy by deploying the previous state of the flake, or on the node
itself.

![The roll back sheet with the recorded system](images/fleet-rollback.png)

The sheet shows the node, the time of the record and the full store path of
the system it goes back to. Nothing runs until you click **Roll Back**.
Pressing Enter does not start it. What the roll back does depends on the goal
of the recorded deploy:

| Goal of the deploy | Roll back                                                                                                   |
| ------------------ | ----------------------------------------------------------------------------------------------------------- |
| Switch             | sets the system profile to the system the node ran, then runs `switch-to-configuration switch`              |
| Boot               | sets the system profile to the old boot default, then runs `switch-to-configuration boot`. Reboot to use it |
| Test               | runs `switch-to-configuration test` of the system the node ran. The boot default is not touched             |

The roll back runs `colmena exec` on the node with a fixed script that takes
only the store path and the goal. It holds the one operation slot like a
deploy, and the Console shows the output. The script needs root on the node,
the same as a deploy. For a node with another `targetUser`, see
[Nodes with another user](#nodes-with-another-user).

The app reads the record again when the roll back starts. If the record is gone
or names another system than the sheet did, nothing runs, and the banner and
the Console say why.

After the roll back, the app checks the status of the node, and the banner
says how it ended. If the recorded system was removed from the node's store,
for example by `nix-collect-garbage`, the roll back changes nothing and the
banner says that the system is no longer on the node. The record is kept in
that case. See
[A roll back says the system is no longer on the node](troubleshooting.md#a-roll-back-says-the-system-is-no-longer-on-the-node).

Cancel works as for a deploy. A node that was activating at that moment can be
left half switched.

## Maintenance

The **Maintenance** menu in the toolbar works on the checked nodes, and without
a checked box on the nodes named below. This machine, nodes without a
`targetHost` and nodes that do not evaluate are left out. The first two entries
open a sheet that names the nodes, and nothing runs before you confirm it. The
rows show where each node is, and the row details show why one failed.

### Collect garbage

**Collect Garbage…** runs `nix-collect-garbage --delete-older-than` as root on
all nodes at once. It deletes the generations older than the days you set (30
by default) and then every store path that nothing uses anymore. The row shows
how much space Nix freed.

The running system and the boot default always stay. A system that a
[roll back record](#roll-back-record) names can be deleted, and the roll back
then says that the system is gone. The boot menu of the node can still list
deleted generations until its next deploy with **Switch** or **Boot**.

### Restart nodes

**Restart Nodes…** restarts nodes in groups, one node at a time by default.
Without a checked box it takes the nodes whose **Reboot** column says
**needed**. For each group, the app:

1. reads the status. If a node of the group does not answer, none of the group
   restarts.
2. restarts the nodes.
3. waits up to 10 minutes until each node runs a new boot.
4. checks their health as after a [deploy with a reboot](#reboot-after-the-deploy).

The next group starts only when the whole group is healthy. The first problem
stops the rest. A restart ends a live test deploy, and the sheet warns about it.
**Cancel** stops the waiting and the later groups. A node that already received
the restart still restarts.

### Update for the next boot

To update the nodes without restarting a service now:

1. Update the flake inputs, see [Inputs](inputs.md).
2. Pick **Deploy for Next Boot…**. It opens the [deploy sheet](#deploy) with the
   goal **Boot** for every node, without a reboot. A goal or a reboot that a node
   [remembers](#options-per-node) is left out, and this deploy changes no
   remembered option.
3. Restart the nodes later with **Restart Nodes…**.

## Install NixOS on a node

> **Warning:** nixos-anywhere erases the disks of the target and everything on
> them. There is no undo. Only a backup made before the install brings the old
> data back. Check the host in the sheet before you type the node name.

The app installs the system of a node on a new machine with
[nixos-anywhere](https://github.com/nix-community/nixos-anywhere). The machine
must accept an SSH login, for example from a NixOS installer or any Linux
system with SSH running. nixos-anywhere then boots its installer with kexec,
partitions the disks with disko and installs the node's system.

A row offers the install button at the left end of its action cell when the
node has disks in its disko config (`disko.devices.disk.<name>.device`), its
options evaluate and it is not this machine. Hover over the button to read
"Install NixOS on alpha with nixos-anywhere…". Nodes without a disko config
get no button.

### Requirements

- nixos-anywhere must be installed. By default the app runs the
  `nixos-anywhere` in your `PATH`. Set **nixos-anywhere:** in
  [the Fleet settings](settings.md#fleet) to **The nixos-anywhere input of the
  flake** to build the `nixos-anywhere` package of the flake's own
  `nixos-anywhere` input instead. To use any other binary, set
  `DRAKEFLAKE_NIXOS_ANYWHERE` to its path before you start the app.
- The flake must have a `nixosConfigurations` entry with the node's name,
  because nixos-anywhere installs that entry and not the colmena node. Without
  one, the Console says so and nothing runs.
- The flake must have no unsaved changes, since nixos-anywhere installs the
  flake as it is on disk.

### The install sheet

![The install sheet of the node alpha](images/fleet-install.png)

The sheet opens with the target of the hive: **Target host:** is the node's
`targetHost`, **User:** is `root` and **Port:** is its `targetPort` or 22. Change
them when the new machine answers at another address than the finished node,
for example the address the installer got by DHCP. These three values are not
saved.

With another port than 22, the sheet asks whether **The port is forwarded to the
node**. Tick it when a router or a virtual machine passes the port on. The
installer that nixos-anywhere starts listens on port 22 of the node, and it is
then reached through the same forwarded port (`--post-kexec-ssh-port`). Without
the tick, nixos-anywhere waits for port 22 of the target host.

Below the node name, a red message names every disk of the node and says that
all data on them is destroyed. When you clear **Partition and format (disko)**,
the message turns into a neutral line saying the disks are not partitioned or
formatted.

| Field                           | nixos-anywhere flag                                                                           |
| ------------------------------- | --------------------------------------------------------------------------------------------- |
| **Phases:**                     | `--phases`, only when a phase is left out. Without disko, no disk is erased                   |
| **Build on:**                   | `--build-on local` for **This machine**, `--build-on remote` for **The new node**             |
| **Hardware config:**            | `--generate-hardware-config nixos-facter` or `nixos-generate-config` with the path below      |
| **Keep the SSH host keys**      | `--copy-host-keys` (on by default), so the installed system keeps the installer's host keys   |
| **Use substitutes on the node** | off adds `--no-substitute-on-destination`                                                     |
| **Print build logs**            | `--print-build-logs`                                                                          |
| **Show trace**                  | `--show-trace`                                                                                |
| **Debug output**                | `--debug`                                                                                     |
| **Write hardware config to:**   | the file nixos-anywhere writes. It must lie inside the flake folder, after links are resolved |
| **Extra files:**                | `--extra-files`, a folder copied to `/` of the new system                                     |
| **kexec image:**                | `--kexec`, an installer image instead of the default one                                      |
| **Disk encryption keys:**       | `--disk-encryption-keys`, a path on the node and a key file on this machine for each row      |
| **SSH options:**                | `--ssh-option`, each as `Name=value`, for example `ConnectTimeout=10`                         |
| **Nix options:**                | `--option name value`                                                                         |

Click **Choose…** next to a path to pick it in the file chooser. The app passes
key files and the kexec image to nixos-anywhere by path and never reads them.
The path of a disk encryption key on the node can have letters, digits and the
characters `/ . _ - + = @ %` only, because nixos-anywhere passes it to a shell
without quotes.

The command field shows the exact command, read-only. It runs in the flake
folder with `--flake .#alpha`. When a value cannot be passed safely, the
command stays empty and a red line says why.

**Erase Disks and Install** (without disko, **Install**) stays disabled until you
type the node name into the field next to **The disks above lose all data. Type
alpha to confirm:** (without disko, **Type alpha to confirm:**). Enter in a field
never starts the install.

### Remembered options

The options of the sheet and the **Write hardware config to:** path are saved
for each flake folder and node, so two flakes with a node of the same name keep
their own. Only what differs from the install defaults in
[the Fleet settings](settings.md#fleet) is saved. The target, the extra files,
the kexec image, the keys and the SSH and Nix options are used for one run only.
Closing the sheet after a change also saves the options, also when the target is not
complete yet. If the options cannot be saved, a message says why.

### While it runs

The install holds the operation slot, like a deploy. The Console shows the
output of nixos-anywhere, and when ssh asks for a password, a bar at
the top of the window asks you for it. The banner above the list says how the install
ended.

The app refuses to start nixos-anywhere when the node is this machine, or when
**Target host:** is `localhost`, a loopback address, an address of this
machine's host name or an address of one of its network interfaces. The Console says which.

Cancel stops nixos-anywhere. A disk it was writing at that moment is left half
written, and the machine may not boot. Run the install again to finish it. The
banner says when no disk was formatted yet. After a cancelled or failed install,
the row of the node shows no old values until the next check.

After a successful install:

- A hardware config that nixos-anywhere wrote is committed with the automatic
  commit when `general.auto_commit` is on and the flake folder is a git
  repository. If git does not know the file afterwards, the Console asks you to
  add it, because the flake only sees files that git knows.
- The flake is read again, so the new file counts.
- The [roll back record](#roll-back-record) and the health check result of the
  node are removed, because both belong to the old system. A run that leaves out
  both the disko and the install phase keeps them.
- The app waits until the new system answers at its `targetHost`, and then
  checks the status of the node. **Cancel** ends only the wait.

## Read the hive again

Click **Refresh** to run `colmena eval` again and replace the list. Do this
after you change the hive in your editor.

The page keeps the rows and their last status while the hive is read again,
and marks the list as being read. This also holds when the app loads the same
flake again, for example after a save or after an install wrote a hardware
config. The **Fleet** entry leaves the sidebar only when the new read finds no
`colmenaHive` output, or when no system of the flake can be loaded. While the
list is being read, **Deploy…**, **Check All Nodes** and the install refuse to start.

If colmena fails, the message above the list says why, and the Console shows
the full output. See
[the fleet entries in Troubleshooting](troubleshooting.md#the-fleet-page-shows-no-nodes).

## Related

- [Flake inputs](inputs.md)
- [Settings](settings.md)
- [Troubleshooting](troubleshooting.md)
