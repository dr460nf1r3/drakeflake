# Binary caches

A binary cache is a server with packages that are already built. Nix downloads a
package from it when the cache has exactly the build your configuration needs.
Otherwise this machine builds the package itself.

The **Binary Caches** page lists the caches of your host and of this machine. To
open it, click **Binary Caches** in the `⋮` menu of the [Inputs](inputs.md) page
or in **Build Times** on the [Installed](installed.md) page, or search for it on
the [Overview](overview.md). **Back to …** returns to the page you came from.

## Read the list

![The caches of a host and where each one is set](images/binary-caches.png)

Each cache has up to two tags:

| Tag                     | Meaning                                                                                                        |
| ----------------------- | -------------------------------------------------------------------------------------------------------------- |
| "set for" and your host | The configuration of the selected host has it in `nix.settings.substituters`.                                  |
| **Nix on this machine** | Nix uses it on this machine, according to `nix config show`. This is what your user sees, not only the system. |

The row also names the files of your flake that set the cache. Click one to open
it in your editor. A cache without a file comes from a module of NixOS or of
an input.

If the host is this machine and only one of the tags is there, the row says why:

- **Not in use yet. Apply the configuration first.**
- Your configuration does not set it. It comes from another file, such as
  `~/.config/nix/nix.conf`.

Nix ignores a package from a cache whose public key it does not know. If no key
has the name of the cache, the row says so and **Add Key…** opens the form with
the address filled in. A cache that signs with a key of another name gets this
message although it works.

**Public Keys** below the caches lists every key with the same tags.

## Check a cache

**Check Cache** asks the server for its description and shows how long the
answer took, the store the cache is for and its priority. Nix asks the cache
with the lowest priority number first. A cache for another store than
`/nix/store` does not work for this machine.

**Check Cache** is only there for addresses that start with `https://`.

## Add a cache

> **Warning:** Whoever holds the key of a cache can put any program on this
> machine, including programs that run as root. Only add a cache whose owner you
> trust with that. To undo it, remove both settings on the **Changes** page and
> apply again. What was already downloaded stays in the store.

1. Click **Add Cache…**.
2. Choose one of the **Known caches**, or enter an address that starts with
   `https://`. For a cache on Cachix the name is enough, for example
   `nix-community`. **Look Up** then gets the address and the key from
   cachix.org.
3. Compare the key with the one on the page of the project. For a known cache
   this was done before the release of the app.
4. Click **Stage** and [apply](applying.md) the changes.

This sets `nix.settings.substituters` and `nix.settings.trusted-public-keys`.
The caches from your other files stay.

The first apply does not use the new cache yet. If you want to use it for a
large package, apply the cache first and add the package afterwards.

If one of the two options is saved for one host only or as an expression, the app
does not change it. Add the cache on the [Options](options.md) page in this case.

### Hosts without nix.enable

With `nix.enable = false` the configuration does not write `nix.conf`, so a cache
in `nix.settings` has no effect and **Add Cache…** is off. This is the usual
setup with Determinate Nix on a Mac. Use the option
`determinateNix.customSettings` of its module or the file
`/etc/nix/nix.custom.conf` instead.

## Find a cache for what you build

**Check Binary Caches** asks which caches have the packages this machine builds.
The button is in two places:

- In **Build Times**, for the packages of the running system.
- In the [preview of an update](inputs.md#preview-an-update), for the packages
  the update would build.

The app asks the caches from your list and the known ones. For a known cache you
do not have, **Add Cache…** follows.

- The servers see the hashes of the packages you ask for, and your internet
  address. From a hash the owner of a cache can tell which package it is when
  the cache has it.
- At most 100 packages are asked for.
- Only caches with an `https://` address are asked.
- A cache that answers with an error may still have the package.
- Only the exact build counts. A package with an overlay, or from an input that
  follows your nixpkgs, has another hash than the build of the project.
- A cache you already have can be in the answer, because it can get a package
  after this machine built it.

## Related

- [Flake inputs](inputs.md)
- [Installed](installed.md)
- [Privacy and security](security.md)
