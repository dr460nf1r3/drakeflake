# Home Manager

Home Manager can be used in two ways, and DrakeFlake supports both:

- As a module of NixOS or nix-darwin. The settings of each user are part of the
  host, and the **Home Manager** page lists them.
- On its own, with `homeConfigurations` in the flake. The home is then a target
  like a host. See [Home Manager on its own](#home-manager-on-its-own).

## Before you start

The page lists options only when your host uses Home Manager as a module.

- Select a system. Without one, the page shows **No system selected**.
- Import Home Manager as a system module in your host configuration:
  - `home-manager.nixosModules.home-manager` on NixOS
  - `home-manager.darwinModules.home-manager` on nix-darwin
- Set up your user in `home-manager.users.<name>`, for example
  `home-manager.users.alice`.

### What the page shows instead of options

| State                               | Page                                        | Card on the Overview        |
| ----------------------------------- | ------------------------------------------- | --------------------------- |
| The app is reading the host         | **Checking for Home Manager…**              | **Checking…**               |
| Home Manager is not imported        | **Home Manager is not set up on this host** | **Not set up on this host** |
| The check failed                    | **Could not check for Home Manager**        | **Could not check**         |
| The configuration does not evaluate | **Could not evaluate your configuration**   |                             |
| The options are being read          | **Reading Home Manager options…**           |                             |

When Home Manager is not set up, the page also explains what to import. When a
check fails, see [Troubleshooting](troubleshooting.md).

## Find and change a Home Manager option

The page works like the [Options](options.md) page. It has a search field, the
area filter, **Set in my configuration** and **Include `<name>` templates**.
Rows show **managed** for options the generated file sets, **staged** for
options with a pending change and **read-only** for options you cannot set.

Names are shown relative to the user. You see `programs.git.enable` instead of
`home-manager.users.alice.programs.git.enable`.

1. If several users have Home Manager, choose the user in the list above the
   search field. The list only appears with more than one user.
2. Search for the option, for example `git`. Tasks in your own words work too
   (see [Find an option](options.md#find-an-option)).
3. Click the option to open its details.
4. Choose a value or a Nix expression, a priority and, if needed, the host.
   This works as described in
   [Change an option](options.md#change-an-option).
5. Click **Stage**.

The change then waits on the **Changes** page, like any other staged change.
Apply it there (see [Reviewing and applying](applying.md)).

![A Home Manager option of the user alice](images/home-manager.png)

Options with named entries, such as `accounts.email.accounts`, have an
**Edit Entries…** button. It works as described in
[Named entries](options.md#named-entries), for the user you chose.

To browse the options as a tree, click **Tree** at the top of the page, and
**List** to go back. The tree starts with the areas of the user you chose. See
[Browse all options as a tree](options.md#browse-all-options-as-a-tree).

## Reload the host

To read your host again, for example after you imported Home Manager or added
a user, click **Refresh** at the top of the page. It is an icon button with the
tooltip "Re-evaluate options and values".

- It reloads the whole host, the same as **Refresh** on the **Options** page.
- It checks again whether Home Manager is set up, then re-evaluates options and
  values.
- It does the same as **Refresh** in [Settings](settings.md#flake-and-host). It
  keeps the cached indexes. To evaluate everything from scratch, use
  **Rebuild Caches** there.
- It is disabled while the app is busy.

## Where the settings go

Home Manager settings are written into the same generated files as your NixOS
settings, as `home-manager.users.<name>.…`. They are applied with the next
system rebuild, because Home Manager runs as part of your system configuration.

With a split layout they go into a `home-manager/<name>/` folder next to the
other parts, using the same layout inside it.

Packages for the environment of a user are added on the **Packages** page. See
[Add a package for a user](packages.md#add-a-package-for-a-user).

## Home Manager on its own

Choose an entry of `homeConfigurations`, for example `alice@alpha`, as the host
in the [setup assistant](setup.md#choose-the-host) or in
**Settings → System**. The list marks these entries with **(Home Manager)**.
This also works on a distribution other than NixOS.

If no host is chosen, DrakeFlake takes the first of these names that exists in
the flake, where `<user>` is your user name:

1. `<user>@<full name of the machine>`
2. `<user>@<hostname>`
3. `<user>@<hostname without the domain>`
4. `<user>`

On NixOS and nix-darwin, the configuration of the system comes first.

### What is different

- The **Options** page lists the options of Home Manager directly, for example
  `programs.git.enable`. The sidebar has no **Home Manager** entry.
- The generated file is a Home Manager module. Packages go to `home.packages`.
- A change always applies to this home. There is no choice of a host and there
  are no specialisations.
- Nothing asks for your password.
- Images, the VM, **Test…**, **Boot…**, the safety timer and the **Impermanence**
  page are not available.

### Apply

**Apply** builds `homeConfigurations."<name>".activationPackage` and runs its
`activate` script in the Console. **Review and Apply…** needs nh. It runs
`nh home switch`, which shows what changes and asks first.

Home Manager does not replace a file that it did not create itself. If there is
such a file, e.g. a `~/.bashrc` you wrote by hand, it changes nothing and the
Console lists the files. You can move them away and apply again, or click
**Try Again with Backups**. Home Manager then renames each file to end in
`.backup`, for example `~/.bashrc.backup`.

A backup is never overwritten. If `~/.bashrc.backup` already exists, the Console
names it and does not offer another try. Move the old backup away first. The same
applies to a symbolic link that something else made, because Home Manager never
makes a backup of a link.

> **Note:** The changes applied with **Try Again with Backups** are not
> committed automatically.

### Generations and cleanup

The **Generations** page lists the generations of your home. **Switch To…** runs
the `activate` script of the older one. The generations of the system are not
listed.

**Cleanup** removes older generations of your home and of your other profiles,
then the unused paths in the store. It does not use nh, because `nh clean all`
cleans the whole system.

### The home of another user

A home can only be built and switched to by its user, in the home folder that
the configuration names and on its platform. For every other home the
**Changes** page offers only **Save only**.

> **Note:** DrakeFlake remembers whom a home belongs to. If you change
> `home.username` or `home.homeDirectory`, use **Settings → System → Rebuild
> Caches**.

## Related

- [Searching and changing options](options.md)
- [Reviewing and applying](applying.md)
- [nix-darwin systems](darwin.md)
- [Targets](targets.md)
