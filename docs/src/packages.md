# Packages

Use the **Packages** page to find, add, remove and try packages. It searches the
nixpkgs your system uses, so the versions it shows are the ones your system
would install.

The page has two views. **Apps** lists desktop apps (see
[Browse apps](#browse-apps)) and opens first once you have downloaded their
list. **All Packages** lists every package and opens first until then. Each view
keeps its search while you use the other one, and the page keeps the view you
chose until you close the app.

## Before you start

- Select a system in **Settings** (see [Settings](settings.md#flake-and-host)).
- The first search builds an index, which takes a few seconds. The page shows
  **Indexing packages…** while it indexes.

If the page shows **Could not index packages**, see
[Troubleshooting](troubleshooting.md).

## Find a package

1. Open **Packages** and click **All Packages** at the top.
2. Type a name or a word from the description into the search field, for
   example `firefox` or `password manager`.
3. Read the results. The line next to the filters shows the number of matches
   and of installed packages, for example "12 matches · 1 installed".
4. If the list ends with **Show More (… Left)**, click it to see more results.

Each row shows the package name, its version and description, and these tags:

| Tag                                     | Meaning                                                                                     |
| --------------------------------------- | ------------------------------------------------------------------------------------------- |
| **installed**                           | Your system or a user has it                                                                |
| **added by DrakeFlake**                 | The generated file installs it                                                              |
| **will be added** / **will be removed** | A staged change                                                                             |
| **customised**                          | Built with your own changes, only for this package. **customised everywhere** is an overlay |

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

The **Apps** view shows desktop apps as cards with their icon, name and a short
description. The number of columns follows the width of the window. The list
only names packages for Linux, so for a macOS system the page has no switch and
shows all packages.

nixpkgs has no such list, so it comes from the
[drakeflake-appstream](https://github.com/dr460nf1r3/drakeflake-appstream)
project on GitHub. The project reads the desktop and AppStream files that the
packages of nixpkgs ship from the binary cache. The first time you open the
view, it offers to **Download** the list, which is about 19 MB with its icons.
The app keeps it in `~/.cache/drakeflake/app-catalog`. **All Packages** works
without the list.

![The apps on the Packages page](images/apps.png)

1. Open **Packages**. If the page shows all packages, click **Apps** at the top.
2. If the view asks for it, click **Download**.
3. Type into the search field, or choose a category instead of
   **All categories**.
4. Click an app, or choose it with the arrow keys and press **Return**. The
   details of its package open next to the cards, with the name, the icon and the
   description of the app. Add it or try it like any other package.

An app has the icon of your icon theme if the theme has one for it. Otherwise it
has the picture from the list, or a package icon if the list has none.

The tags are the same as in **All Packages**. Names and descriptions are
shown in the language of your desktop if the list has them, otherwise in
English.

The line below the cards shows the date of the list. **Download Newest List**
gets it again. Apps that were added to nixpkgs after that date are missing, and
the line says so when the list is older than 14 days. Search for them in
**All Packages** instead. When no app matches, **Search All Packages** takes your
text there. Apps whose package your nixpkgs does not have are left
out.

The line also says if the project has published a newer list. The app never
replaces the list by itself. If a download fails, the view keeps the list it has
and shows the error.

If the error says that a file does not match the manifest, its size or SHA-256
checksum is not the published one, so the app did not use the file. This can
happen while the project publishes a new list. Try again later.

> **Note:** Packages inside of a package set, for example `kdePackages.kate`,
> have no **installed** tag, even if your system has them.

## Add a package

1. Click **Add** in the package's row. On its details page, click **Add** and
   choose **Add to System** in the menu.
2. Check the row. It now shows **will be added** and an **Undo** button.
3. Apply the change on the **Changes** page (see
   [Reviewing and applying](applying.md)).

> **Note:** Adding only stages the change. Nothing is installed until you apply
> it. Click **Undo** to take it back before that.

### Add a package to a specialisation

On NixOS the details page also has **Applies to:**. Choose a specialisation or
**New specialisation…**, then choose **Add to Specialisation** in the **Add**
menu. The package is then only installed while that specialisation runs. See
[Specialisations](options.md#specialisations).

A tag names the other specialisations the package is in, for example "in
specialisation gaming". To take it out again, choose the specialisation and click
**Remove from Specialisation**.

A package from another channel or a pull request always applies to the whole
system, so **Take From Another Channel…** is off while a specialisation or a user
is chosen. Choose "The whole system" first.

### Add a package for a user

**Applies to:** on the details page also lists the users of the system. Choose a
user, then choose **Add to User …** in the **Add** menu. The package is then only
available to that user. **Add** in the list always adds to the whole system.

- A user with Home Manager gets the package through `home.packages`.
- Any other normal user gets it through `users.users.<name>.packages`. On
  nix-darwin, only the users that your configuration defines in `users.users`
  are listed.

If the users are missing, they are still being read, or their evaluation failed
and the **Console** shows the error.

To take the package away again, choose the user and click
**Remove from User …**.

To move a package that DrakeFlake added, choose where it should go under
**Applies to:** and click **Move Here From the System** or
**Move Here From User …**. The button is missing for a package from another
channel.

### Add a package to your own file

**Add to System** writes to the generated file. To put the package into a list
in a file you wrote, choose **Add to My File…** in the **Add** menu
of the details page:

1. Choose under **Applies to:** who gets the package, then choose
   **Add to My File…** in the **Add** menu. The app evaluates the configuration to
   find the lists, which can take a few seconds.
2. Click a file. The name of the option is below it. Files that already have a
   list come first. **New List in …** means that the file has no list for this
   option yet, and that the app adds one. A file that cannot take the package is
   disabled, with the reason below it.
3. Read the diff. Under the name of the file, **Used by:** lists the hosts of the
   flake that import it. They all get the package.
4. Click **Change 1 File**.

> **Warning:** This writes to a file you wrote yourself. It does not rebuild the
> system, but the next rebuild installs the package. The change is not committed.

![Choosing the file for the package figlet](images/own-package.png)

The package goes into the first plain list that does not depend on a condition.
It is written like its neighbours: as `git` below `with pkgs;`, otherwise as
`pkgs.git`, and on a line of its own if they have one. In a sorted list it goes
to its alphabetical place, otherwise to the end.

For the whole system, files with a list in `fonts.packages` are offered as well.
A module of a Home Manager user is only offered if it already sets
`home.packages`.

After the write the app evaluates the list again. If the package is not in it, for
example because another file sets the list with `lib.mkForce`, a message says so
and offers **Undo**.

The entry is off while a specialisation is chosen, for a package that is
already installed at this place, and if your nixpkgs does not have the package. A
package that nixpkgs refuses to build has to be
[allowed](#allow-unfree-insecure-and-broken-packages) first.

## Use the module instead of the package

Many programs have a module which does more than install the package. For example,
`programs.steam.enable` also sets up what Steam needs from the system. If the
details page finds such a module in `programs` or `services`, it names the module
and shows its description.

**Use the Module Instead** stages the option with the value `true`. If
DrakeFlake added the package itself, or if its addition is staged, the package
is taken out at the same place.

With a user of Home Manager chosen, the app looks for a module of Home Manager.
Its options need to be read first (see [Home Manager](home-manager.md)).

If several modules match the package, none is shown.

## Allow unfree, insecure and broken packages

nixpkgs refuses to build some packages unless your configuration allows them.
When you stage such a package, a message appears on the details page and on the
**Packages** page. Click **Allow…** to see what can be
staged.

If the check itself fails, the **Console** says "Could not check whether nixpkgs
builds the staged packages".

### Unfree packages

1. Click **Allow…** in the message.
2. Choose **Only … (recommended)** or **All unfree packages**. The second one is
   missing when another file of your configuration sets `allowUnfree`.
3. Click **Stage** and [apply](applying.md) the change.

A package that wraps another one is allowed together with it, for example `steam`
with `steam-unwrapped`. Other packages it is built from are not checked. When one
of them is unfree, the build fails and names it. Allow it in your own files, or
choose **All unfree packages**.

### Insecure packages

The dialog lists the known vulnerabilities from nixpkgs. **Stage** allows only
this name and version, for example `olm-3.2.16`. After an update to another
version, nixpkgs refuses the package again.

> **Warning:** The listed problems are not fixed in this version. Every user and
> service that runs the package is exposed to them.

### Broken packages

For a package that is marked as broken there is only a warning, because the build
is known to fail.

### When the exception has to be added by hand

The dialog shows the line and the file it belongs in, with **Copy** instead of
**Stage**, when:

- another file already sets `allowUnfreePredicate`, `allowInsecurePredicate` or
  `permittedInsecurePackages`,
- another file sets `nixpkgs.config` with a priority such as `lib.mkForce`,
- the flake creates the package set itself, for example with `nixpkgs.pkgs` or
  `readOnlyPkgs`.

### Where the exceptions go

| Allowed           | In the generated file                                                      |
| ----------------- | -------------------------------------------------------------------------- |
| One package       | `nixpkgs.config.allowUnfreePackages`, or `allowUnfreePredicate` without it |
| All packages      | `nixpkgs.config.allowUnfree`                                               |
| Insecure packages | `nixpkgs.config.permittedInsecurePackages`                                 |

To take an exception back, remove it under **Managed by DrakeFlake** on the
**Changes** page.

## Remove a package

1. Click **Remove** in the package's row, or **Remove from System** on its
   details page. For a package of a user, see
   [Add a package for a user](#add-a-package-for-a-user).
2. Check the row. It now shows **will be removed** and an **Undo** button.
3. Apply the change on the **Changes** page.

**Remove** is for packages that the app added itself. Packages installed by your
own configuration show **Set in your configuration** in the list and
**Installed by your configuration** on the details page. To remove one of those,
see [Remove a package from your own file](#remove-a-package-from-your-own-file).

To take back a staged addition or removal, click **Undo**.

### Remove a package from your own file

1. Open the package's details and click **Remove from My File…**. The app
   evaluates `environment.systemPackages`, `fonts.packages` and the packages of
   every user to find the files that list the package.
2. Click the file to take the package from.
3. Read the diff, then click **Change 1 File**.

> **Warning:** This writes to a file you wrote yourself. It does not rebuild the
> system, but the next rebuild removes the package. The change is not committed.

A comment on the same line goes with the package if nothing else is on that line.
Other comments stay.

"Listed in …" names what else installs the package, for example a module of NixOS
or the generated file. The package stays installed because of it, and the review
says so. A package that is only a dependency of another one is not named there.
See [Find out why something is installed](installed.md#find-out-why-something-is-installed).

The app removes `pkgs.git`, and `git` in a list below `with pkgs;`. It also looks
into lists that are joined with `++`, and into `lib.mkBefore`, `lib.mkAfter`,
`lib.mkDefault`, `lib.mkForce`, `lib.mkIf` and `lib.optionals`. If the package
depends on a condition, the review says so. The file is disabled in these cases:

- The package is written in another form, for example through a variable.
- The file lists the package more than once.
- A `let`, a `rec` or a function gives `pkgs` or the name of the package another
  meaning at this place.
- You may not write to the file or its folder.

A changed package such as `(vim.override { … })` is another package than the one
in nixpkgs, so the app does not find it. Remove it by hand.

### Where added packages go

Added packages are written as `environment.systemPackages` into the generated
file:

- with a split layout, into `packages.nix`
- with a custom layout rule for `environment.systemPackages`, into the file of
  that rule

A [customised package](#customise-a-package) is written to the same place. An
overlay is written as `nixpkgs.overlays`, and each patch into a file of its own
in `patches/<package>/`.

Packages of a specialisation are written as `environment.systemPackages` inside
of `specialisation.<name>.configuration`, with a split layout into
`specialisation.nix`.

Packages of a user are written as `home-manager.users.<name>.home.packages` or
`users.users.<name>.packages`. With a split layout, packages from Home Manager go
into the folder `home-manager/<name>/`, and the others into the file for `users`.

> **Note:** DrakeFlake 1.1.0 and older do not know packages of users, customised
> packages and exceptions for unfree and insecure packages. They can read the
> generated file, but the next save with such a version removes all of them from
> it.

The layout is chosen in the setup assistant (see
[First start: the setup assistant](setup.md)).

### Packages from a package set

Packages from a package set are mostly libraries. They usually belong in an
environment, for example `python3.withPackages`, rather than directly in the
system packages. The details page shows a note about this, unless the package is
an app of the list.

## Take a package from another channel

If the version in your nixpkgs is too old, or the newest one is broken, you can
take a single package from another channel.

1. Open the package's details, click **Add** and choose
   **Take From Another Channel…**.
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
  `allowUnfree`. Your overlays are not applied. Whether nixpkgs refuses it is not
  checked in advance.
- Each further revision of nixpkgs makes evaluating the system slower and uses
  more memory.
- If your configuration also installs the package, the pinned one wins.

> **Warning:** GitHub answers with commits from forks of nixpkgs as well. Only
> enter a revision you know.

The details page shows the tag "from …" for such a package. To go back, click
**Use the Normal Package**.

## Customise a package

The **Customise** tab of the details page changes the arguments of a package,
which are the libraries it is built with and switches for optional features. It
also adds patches and build flags.

A customised package is not in any binary cache, so Nix builds it on your
machine. A small tool takes a minute, a browser takes hours. After an update of
your inputs the package is built again.

Changes that you did not stage are kept until the app closes.

![The arguments of a package and what nixpkgs uses for each](images/customise.png)

A package from another channel or a pull request cannot be customised, and
neither can a package while a specialisation or a user is chosen under
**Applies to:**. The tab then shows the reason.

**Stage**, **Check Package** and **Test Build** are at the top of the details
page while the tab is open.

### Change an argument

1. Open the package's details and click **Customise**.
2. Find the argument in the list, or type into the search field.
3. For a switch, choose **On** or **Off**. For any other argument, click
   **Change…**, choose the value and click **Use**.
4. Click **Stage**. The app evaluates the package first and only stages it if
   that works.
5. [Apply](applying.md) the change.

"nixpkgs decides with" means that the value is calculated, for example from the
platform. "Belongs to" names the arguments that only have an effect together,
such as a switch and the library it needs. The undo button of a row goes back to
the default.

- The kind of an argument is taken from its value and its name. If it was only
  concluded from the name, the row has the tag **guessed kind**.
- **Show all arguments** adds the arguments of the build itself, for example
  `fetchFromGitHub`. They can only be changed with a Nix expression.
- **Nothing (null)** is only offered if nixpkgs uses `null` itself or the
  package has a switch for the argument.
- **Nix expression** is available for every argument and is checked by Nix. Use
  `pkgs` for the packages of your system.

For an argument that takes a package, the app lists what could also fit: other
versions and variants of the same package, and known replacements from other
projects, for example `libressl` for `openssl`. The app does not know whether
the package builds with them.

Some packages, such as `mpv` and `firefox`, only wrap another one. The tab then
shows the arguments of the wrapper and offers to customise the program itself,
for example `mpv-unwrapped`. The wrapper only uses it if you customise it
**Everywhere (overlay)**, so this scope is chosen for you.

### Add patches and flags

Choose **Patches and Flags** instead of **Arguments** to change how the package
is built:

- **Add a File…** adds a patch from your computer.
- **Download…** loads a patch from an `https` address once.
- The fields below add flags and dependencies to the ones of nixpkgs, one entry
  on each line. Only the fields of the build system of the package are shown,
  for example CMake.
- **Skip the tests of the package** helps if a test fails because of your change.

The app shows a patch before it is used. Its text is stored in your flake, so a
rebuild does not need the address any more. A patch can have at most 256 KiB.

> **Warning:** A patch from the internet is code of a stranger. It runs on your
> machine as part of the package. Read it before you click **Use Patch**.

A pull request of the project works as an address too, for example
`https://github.com/aristocratos/btop/pull/1234`. The app then shows its title
and whether it is merged. Commits that are added to the pull request later do not
change your patch. If the pull request belongs to another repository than the
one nixpkgs builds the package from, the app shows a warning.

A pull request of nixpkgs cannot be a patch, because it changes how packages are
built and not the source of the program. Click **Use a Package From This…** in
the error to take the package from the pull request instead.

### Use another version

If another channel or a pull request of nixpkgs has the version you want,
[take the package from there](#take-a-package-from-another-channel). It comes
with the build steps that belong to the version, and often with a finished
build. **Version and Source** is for a version that nobody has packaged yet. It
downloads the source of that version and builds it with the steps of the old
one.

1. Open the package's details, click **Customise** and then **Version and
   Source**.
2. Click **Find Versions** and choose one, or enter a tag or a full commit hash
   of 40 characters.
3. Click **Download Source**. The app shows the address, the size and the hash
   of the source.
4. Click **Test Build** to see whether it compiles.
5. Click **Stage** and [apply](applying.md) the change.

![The downloaded source of btop 9.1.0](images/package-version.png)

Nix calculates the hash on your machine, and you cannot enter one yourself. The
hash only proves that the source stays the same. It does not tell whether the
source is safe.

The list has the newest 100 versions, and previews such as `9.1.0-rc1` are in
it. A tag that is written differently from the one nixpkgs uses is not listed,
but you can enter it.

**Patches From nixpkgs** lists the patches that nixpkgs adds to the package. If
the build log says that a patch does not apply, switch it off. The new version
often has the fix already.

The page says how long the last build of the package took, if your running system
was built with it on this machine. For browsers, compilers, kernels, Electron and
Qt WebEngine it says that they build for hours.

The version cannot be changed for these packages, and the page names the reason:

- The package has a second hash for what it downloads during the build. This is
  the case for most programs written in Go and Rust, and for many that use npm.
- The source does not come from GitHub.
- nixpkgs downloads the source in a special way, for example with submodules.

The version stays when you update your inputs, so it can become older than the
one of nixpkgs. Once nixpkgs has the same or a newer version, the **Changes**
page and the details of the package say so. **Use the One of nixpkgs** stages
the version of nixpkgs. Your other changes of the package stay.

### Only this package or everywhere

- **Only this package**: your system gets the customised package. Packages that
  depend on it keep the one of nixpkgs. If you have not added the package yet,
  applying the change installs it. A user who has the package in their own list
  gets the customised one too.
- **Everywhere (overlay)**: an overlay replaces the package for the whole system.
  Everything that depends on it is built on your machine too. For a library such
  as `zlib` this is nearly the whole system.

The check of an overlay evaluates your whole system, so it takes longer. An
overlay your system cannot use is not staged. This happens for example if you
add a package to `zlib` that needs `zlib` itself. Nix then stops with
`infinite recursion encountered`. Use **Only this package** in this case.

An overlay is not possible for packages of a set, such as
`python3Packages.numpy`, or if your flake creates its `pkgs` itself and sets
`nixpkgs.pkgs`. The generated file is not written either while DrakeFlake
manages `nixpkgs.overlays` with the priority **Replace**, because this would
drop the overlay of the package. For
[Home Manager on its own](home-manager.md#home-manager-on-its-own) there is only
**Only this package**.

### Test the build

**Check Package** only evaluates the package, so it does not show whether it
compiles. **Test Build** builds this one package and shows the progress in the
[Console](applying.md#the-console). Your system and your flake do not change.

### Go back

Open the **Customise** tab again and choose **Remove Customisation** in the menu,
or remove the entry under **Managed by DrakeFlake** on the **Changes** page. Then
apply. The package stays installed as nixpkgs builds it.

### Limits

- An update of your inputs can remove an argument. The **Changes** page then
  shows which package has the problem. Click **Open …** there and remove the
  change.
- `python3.withPackages` and similar environments cannot be made here. Set the
  option with a Nix expression instead.

## Read a package's details

Click a package to see its details. The top shows what it is, its version and
license with its tags, and for an app also the name of the package. **Add**,
**Try It** and **Homepage**, which opens the website of the project, are below.
The rest is in three tabs:

- **About** shows the table below.
- **Customise** changes how the package is built. See
  [Customise a package](#customise-a-package).
- **Why Here?** shows what in the running system needs the package. See
  [Follow a dependency](installed.md#follow-a-dependency).

If the running system does not have the package under this name, **Why Here?**
offers **Search in Installed**, since a package can have another name in the
store.

| Field            | What it shows                                                                         |
| ---------------- | ------------------------------------------------------------------------------------- |
| description      | What the package is                                                                   |
| **Program:**     | The program it runs                                                                   |
| **License:**     | Its license                                                                           |
| **Maintainers:** | The nixpkgs maintainers                                                               |
| **Outputs:**     | The package's outputs                                                                 |
| **Defined in:**  | The file that defines it, with a link to GitHub unless the file is outside of nixpkgs |

Tags show whether it is **unfree** or **marked broken** (see
[Allow unfree, insecure and broken packages](#allow-unfree-insecure-and-broken-packages)).
**Close** closes the details.

![Details of the firefox package](images/package-details.png)

![The Why Here? tab of the qemu package](images/package-why.png)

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
