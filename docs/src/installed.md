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
