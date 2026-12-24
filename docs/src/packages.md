# Packages

Use the **Packages** page to find, add, remove and try packages. It searches the
nixpkgs your system uses, so the versions it shows are the ones your system
would install.

## Before you start

- Select a system in **Settings** (see [Settings](settings.md#system)).
- The first search builds an index, which takes a few seconds. The page shows
  **Indexing packages…** while it indexes.

If the page shows **Could not index packages**, see
[Troubleshooting](troubleshooting.md).

## Find a package

1. Open **Packages**.
2. Type a name or a word from the description into the search field, for
   example `firefox` or `password manager`.
3. Read the results. The line next to the filters shows the number of matches
   and of installed packages, for example "12 matches · 1 installed".
4. If the list ends with **Show More (… Left)**, click it to see more results.

Each row shows the package name, its version and description, and these tags:

| Tag                                     | Meaning                        |
| --------------------------------------- | ------------------------------ |
| **installed**                           | Your system already has it     |
| **added by DrakeFlake**                 | The generated file installs it |
| **will be added** / **will be removed** | A staged change                |

![Searching packages for firefox](images/packages-search.png)

If nothing matches, the page shows **No matching packages**. Try another name
or a word from the description.

### Filters

- **Top-level packages**: choose a package set instead, such as
  `python313Packages`, `haskellPackages` or `vimPlugins`. Type into
  **Filter package set** to find a set. A set is indexed the first time you
  choose it and kept until your flake changes.
- **Installed only**: show only packages your system has.
- **Search by command**: find the package that provides a program, for example
  `rg` finds `ripgrep`. See [Search by command](#search-by-command).

![Searching inside the vimPlugins package set](images/package-set.png)

### Search by command

Use this when you know a program's name but not its package.

1. Check **Search by command**.
2. Type the program name, for example `rg`. Programs are matched by their exact
   name in `bin/`.
3. Read the result. It lists the packages that provide the program, or says
   **No package has a program named …**.

With a package set or **Installed only** chosen, only packages of that set or
installed packages are listed.

This search uses the nix-index database. If you do not have one in
`~/.cache/nix-index`, the page offers to **Download** it:

- It is a prebuilt database from the nix-community/nix-index-database project
  on GitHub.
- It is about 100 MB and updated weekly.
- The app downloads the database for the machine it runs on (Linux or macOS,
  and its CPU architecture).
- The app keeps its copy in `~/.cache/drakeflake/nix-index`.

The page shows **Downloading the command index…** while it downloads. If the
download fails, the page shows the error and offers **Download** again.

## Browse apps

**Browse Apps** at the top of the **Packages** page lists desktop apps with their
icon, name and a short description. It is offered for NixOS systems only.

nixpkgs has no such list, so it comes from the nixos-appstream-data project of
Snowfall on GitHub. The first time you open the page, it offers to **Download**
the list, which is about 12 MB. The app keeps it in
`~/.cache/drakeflake/app-catalog`.

![Browse Apps next to the package list](images/apps.png)

1. Open **Packages** and click **Browse Apps**.
2. If the page asks for it, click **Download**.
3. Type into the search field, or choose a category instead of
   **All categories**.
4. Click an app. The details page of its package opens, with the name, the icon
   and the description of the app. Add it or try it like any other package.

The tags are the same as in the list of packages. Names and descriptions are
shown in the language of your desktop if the list has them, otherwise in
English.

The line next to the categories shows how old the list is. Apps that were added
to nixpkgs after that date are missing. Search for them on the **Packages** page
instead. Apps whose package your nixpkgs does not have are left out.

If the project has published a newer list, the page offers **Refresh**. The app
never replaces the list by itself. If a download fails, the page keeps the list
it has and shows the error.

> **Note:** Packages inside of a package set, for example `kdePackages.kate`,
> have no **installed** tag, even if your system has them.

## Add a package

1. Click **Add** in the package's row, or **Add to System** on its details
   page.
2. Check the row. It now shows **will be added** and an **Undo** button.
3. Apply the change on the **Changes** page (see
   [Reviewing and applying](applying.md)).

> **Note:** Adding only stages the change. Nothing is installed until you apply
> it. Click **Undo** to take it back before that.

### Add a package to a specialisation

On NixOS the details page also has **Applies to:**. Choose a specialisation or
**New Specialisation…**, then click **Add to Specialisation**. The package is
then only installed while that specialisation runs. See
[Specialisations](options.md#specialisations).

A tag names the other specialisations the package is in, for example "in
specialisation gaming". To take it out again, choose the specialisation and click
**Remove from Specialisation**.

A package from another channel or a pull request always applies to the whole
system, so **Take From Another Channel…** is off while a specialisation is
chosen. Choose "The whole system" first.

## Remove a package

1. Click **Remove** in the package's row, or **Remove from System** on its
   details page.
2. Check the row. It now shows **will be removed** and an **Undo** button.
3. Apply the change on the **Changes** page.

The app only removes packages it added itself. Packages installed by your own
configuration show **Set in your configuration** in the list and
**Installed by your configuration** on the details page. Remove those in your
own files.

To take back a staged addition or removal, click **Undo**.

### Where added packages go

Added packages are written as `environment.systemPackages` into the generated
file:

- with a split layout, into `packages.nix`
- with a custom layout rule for `environment.systemPackages`, into the file of
  that rule

Packages of a specialisation are written as `environment.systemPackages` inside
of `specialisation.<name>.configuration`, with a split layout into
`specialisation.nix`.

The layout is chosen in the setup assistant (see
[First start: the setup assistant](setup.md)).

### Packages from a package set

Packages from a package set are mostly libraries. They usually belong in an
environment, for example `python3.withPackages`, rather than directly in the
system packages. The details page shows a note about this, unless you opened it
from **Browse Apps**.

## Take a package from another channel

If the version in your nixpkgs is too old, or the newest one is broken, you can
take a single package from another channel.

1. Open the package's details and click **Take From Another Channel…**.
2. Choose the **Channel**. For an older release or a fixed commit, choose
   **Another channel or revision** and enter for example `nixos-26.05` or a full
   commit hash of 40 characters.
3. Optionally enter in **Note (optional)** why it comes from there.
4. Click **Look Up**. The app shows the version, or says that the channel has no
   such package. The first look into a channel downloads about 50 MB.
5. Click **Stage** and [apply](applying.md) the change.

The generated file names the revision and the hash of that nixpkgs. Your
`flake.nix` and `flake.lock` stay as they are, and updating your inputs does not
move the package. Update it on the
[Inputs](inputs.md#packages-pinned-by-drakeflake) page.

- All packages from one channel share one revision. If the channel is in use
  already, the next package comes from the same revision.
- The package is built with the `nixpkgs.config` of your system, for example
  `allowUnfree`. Your overlays are not applied.
- Each further revision of nixpkgs makes evaluating the system slower and uses
  more memory.
- If your configuration also installs the package, the pinned one wins.

> **Warning:** GitHub answers with commits from forks of nixpkgs as well. Only
> enter a revision you know.

The details page shows the tag "from …" for such a package. To go back, click
**Switch to the Normal Package**.

## Read a package's details

Click a package to see its details. The **About** section shows:

| Field            | What it shows                                                                         |
| ---------------- | ------------------------------------------------------------------------------------- |
| description      | What the package is                                                                   |
| **Program:**     | The program it runs                                                                   |
| **License:**     | Its license                                                                           |
| **Homepage:**    | The project's website                                                                 |
| **Maintainers:** | The nixpkgs maintainers                                                               |
| **Outputs:**     | The package's outputs                                                                 |
| **Defined in:**  | The file that defines it, with a link to GitHub unless the file is outside of nixpkgs |

Tags show whether it is **unfree** or **marked broken**. **Homepage** at the top
opens the project's website. **Close** closes the details.

![Details of the firefox package](images/package-details.png)

## Try a package without installing it

**Try It** runs a package without installing it. It is offered for packages
that declare a program to run.

1. Open the package's details.
2. Click **Try It**. The app builds the package from your system's nixpkgs. A
   message on the details page says so, and the progress shows in the
   **Console**.
3. Wait. The package starts by itself when it is ready:
   - An app with a desktop entry opens as a window.
   - A command-line tool opens in a terminal with the package's programs
     available.

Your system does not change. Tried packages are kept so they start quickly next
time. To free their space, use **Remove Tried Packages (…)** on the **Cleanup**
page (see [Generations, cleanup and actions](maintenance.md#cleanup)).

If the package does not start, check the **Console** for the error (see
[Reviewing and applying](applying.md#the-console)).

## Related

- [Reviewing and applying](applying.md)
- [Searching and changing options](options.md)
- [Generations, cleanup and actions](maintenance.md)
- [Troubleshooting](troubleshooting.md)
