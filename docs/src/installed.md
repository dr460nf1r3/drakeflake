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

If many packages need the same one, eight chains are shown and the last line
counts the others. A library such as glibc is needed by hundreds.

A `nixos-system-…` inside a chain is a specialisation of your system.

On the details of an installed [package](packages.md), **Why is it here?**
opens this page with its name. If nothing matches, the package has another name
in the store. Search for a part of it.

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

**Build Times…** lists the packages of the running system that this machine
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

**Who Has It?** asks your binary caches and a few known ones which of these
packages they have. See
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
