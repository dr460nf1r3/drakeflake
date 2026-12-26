# Installed

The **Installed** page lists every store path of the running system, how much
space it takes and what brings it in. It always describes this machine, also
when another host is selected.

![The Installed page with an expanded package](images/installed.png)

## Find out why something is installed

1. Enter a part of the name, for example `chromium`. Several words must all
   match.
2. Click the row.

Each line that opens ends at the package, and every part needs the next one.
The text above it names where the chain begins:

| Text                                                   | Meaning                                                                                                    |
| ------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------- |
| **Through environment.systemPackages, …**              | You or a module added it. The button next to the text opens the option, which lists the files that set it. |
| **Through home.packages of Home Manager, …**           | The same, for a user with Home Manager.                                                                    |
| **Through the packages of a user (…)**                 | It is in `users.users.<name>.packages`.                                                                    |
| **Through hardware.firmware**                          | It is firmware.                                                                                            |
| **Through the systemd unit …**                         | A service starts it or refers to it.                                                                       |
| **Through your user profile (nix profile or nix-env)** | It was installed by hand, outside of the configuration.                                                    |
| **Through the system itself, set by a module**         | Another part of the system refers to it, such as a file in `/etc`.                                         |

Next to each row is its size and how much the store gets free without it. The
system itself has the tag **the system itself** and frees nothing. To read the
running system again, click **Refresh**.

If many packages need the same one, eight chains are shown and the last line
counts the others. A library such as glibc is needed by hundreds.

A `nixos-system-…` inside a chain is a specialisation of your system.

## Follow a dependency

**Show Dependencies** in an opened row answers the same question step by step:
which package needs this one, what needs that package, and so on. The tab
**Why Here?** in the details of a [package](packages.md#read-a-packages-details)
shows the same rows.

![What needs qemu in the running system](images/dependencies.png)

Each row is a package. Click a row to open it. A row that leads to only one
other package opens that one too, down to the next fork. The arrow keys work as
well.

| Direction     | Rows below a row                                          |
| ------------- | --------------------------------------------------------- |
| **Needed by** | The packages that need it.                                |
| **Needs**     | The packages it needs, the one that frees the most first. |

With **Needs**, the sizes do not add up, because other packages can need the
same row. Select **Only what nothing else needs** to see what would go away
together with the package. These rows and the package itself add up to its
**frees …**. A library that two of the packages share then stands next to them.

- **shown above** marks a package that an earlier row has already. **Go to the
  First** jumps there.
- A row lists 50 packages at first. Click **Show More (… Left)** for the next 50.
- The search looks through the whole tree, also below closed rows. Click a match
  to see only the ways that lead to it. **Show All** brings the other rows back.

The row you clicked has these buttons, as far as they apply:

| Button                   | What it does                                                                                |
| ------------------------ | ------------------------------------------------------------------------------------------- |
| **Start Here**           | Makes the package the first row.                                                            |
| **Find the File**        | Asks Nix for the file that makes one of the two packages need the other.                    |
| **Show …**               | Opens the option that lists the packages.                                                   |
| **Remove from My File…** | See [Remove a package from your files](#remove-a-package-from-your-files).                  |
| **Package Details**      | Opens the [package](packages.md) with the same name in nixpkgs.                             |
| **Build Log**            | Prints the log in the **Console**, if this machine built the package and has the log still. |
| **Copy Path**            | Copies the store path.                                                                      |

**Find the File** reads the whole package, which takes a while for a large one.
**Cancel** stops it. With **Only what nothing else needs**, the answer can name
packages between the two rows.

A dependency is a store path that Nix found in a file of the package. The package
can use it, but it does not have to. What was only needed to build a package is
not shown.

If the page says **Not found under this name**, the package has another name in
the store. Click **Search in Installed** and enter a part of the name.

A package of a system that does not run yet has the same page. See
[Check the impact](applying.md#check-the-impact).

## Remove a package from your files

If a package is directly in `environment.systemPackages`, in `home.packages` or in
the packages of a user, its opened row has the button **Remove from My File…**. It
lists the files that install the package and shows the change before it is
written. See
[Remove a package from your own file](packages.md#remove-a-package-from-your-own-file).

The files are those of the selected system, which can be another one than this
machine. The button is missing if the selected system does not have the package,
or if the package has another name in nixpkgs than in the store. Use the details
page of the [package](packages.md) in this case.

## Move packages into the configuration

If you installed packages with `nix profile` or `nix-env`, a message at the top
of the page counts them. **Show** lists them:

1. Click **Add to Configuration**. The package is staged like any other. See
   [Reviewing and applying](applying.md).
2. Apply your changes.
3. Click **Remove From Profile**. Until then, the copy in the profile can hide
   the one from the configuration, and it keeps its old version.

If the list says that nixpkgs has no such package, it came from another flake or
has another name there. Search for it in [Packages](packages.md). In an old
`nix-env` profile the attribute is guessed from the name, so check **Details**
before you add it.

## Find out what your machine compiles

**Build Times** lists the packages of the running system that this machine
built itself because no binary cache had them, the longest build first. The sum
of all builds is at the top. Builds that run at the same time are all counted in
full, so the sum can be longer than the rebuild was.

Each row shows how the package gets into the system. **Show
environment.systemPackages** opens the option. **Build Log** prints the log of
the build in the **Console**.

If the cause is certain, the row names it:

- **An overlay of your configuration changes it, or something it is built
  from.** Without the overlays in `nixpkgs.overlays`, it would be another build. Remove the overlay
  if you no longer need it.
- **Its license is unfree, and the public cache of NixOS has no unfree
  packages.** Another binary cache may have it.

**Check Binary Caches** asks your binary caches and a few known ones which of
these packages they have. See
[Find a cache for what you build](binary-caches.md#find-a-cache-for-what-you-build).

The causes appear a few seconds after the list. They need the configuration of
this machine to be selected, and packages that still build the same way as in
the running system. For all other packages no cause is shown, for example for
one that comes from another flake or was changed with `override`.

- A package that took less than 10 seconds is only counted. Units and
  configuration files are built on every machine.
- Downloads are not listed.
- Nix does not store the duration. It is the time between the creation of the
  log file in `/nix/var/log/nix/drvs` and the last change of it. If a build
  failed or was stopped and ran again the next day, that day is included.
- **time unknown** means that there is no log, for example with
  `keep-build-log = false`, or that the file system does not record when a file
  was created.

## Find what takes space

| Order                    | Sorts by                                                      |
| ------------------------ | ------------------------------------------------------------- |
| **Frees the most first** | The size of the package and of everything that only it needs. |
| **Largest first**        | The size of the package alone.                                |
| **By name**              | The name.                                                     |

The first number of a row, **frees …**, is what the system would shrink by
without this package. What other packages need too is not counted, so removing
two packages can free more than the sum of both.

**Only with several versions** keeps the packages that are there in more than
one version. This often comes from a flake input with its own nixpkgs. See
[Flake inputs](inputs.md) for how to make it follow yours.

> **Note:** Removing a package from the configuration frees nothing by itself.
> Earlier generations keep it until a [cleanup](maintenance.md#cleanup) removes
> them.

The list has 300 rows at most. The search narrows it down.
