# Check-Up

The **Check-Up** page lists leftovers in the Nix files of your flake: inputs
nothing uses, inputs with their own copy of another one, packages listed twice,
dead code and expressions that can be written better. On request it also lists
settings that have no effect. Most entries have a fix, which you see as
a diff before a file is changed.

![The Check-Up page with the diff of three fixes](images/checkup.png)

The check runs when you open the page. After an edit in another program, click
**Check for Leftovers**. With **Show** you choose one kind of entry.

| Label                | Meaning                                                                           | Found by                                        |
| -------------------- | --------------------------------------------------------------------------------- | ----------------------------------------------- |
| **unused input**     | No Nix file of the flake mentions the input                                       | DrakeFlake                                      |
| **second copy**      | An input has its own locked copy of an input you have, for example `nixpkgs`      | DrakeFlake                                      |
| **repeated package** | The configuration lists a package twice for the system or for a user              | DrakeFlake                                      |
| **dead code**        | A binding, an argument or an import is never used                                 | [deadnix](https://github.com/astro/deadnix)     |
| **improvement**      | A shorter or clearer way to write the same, for example `inherit` or no `== true` | [statix](https://github.com/oppiliappan/statix) |
| **no effect**        | The system is the same without the setting                                        | DrakeFlake                                      |

deadnix and statix only run when they are installed. A message on the page names
the missing ones, and its buttons open them in [Packages](packages.md). statix
follows the `statix.toml` of your flake.

Files that DrakeFlake generates are not listed, because the next change would
write them again. Files that git ignores are left out.

## Fix an entry

1. Click **Fix…** on an entry, or **Fix All…** for everything in the list that
   can be fixed. deadnix only fixes whole files, so **Fix…** on dead code fixes
   all dead code of that file.
2. Read the diff of every file on the **Review Fixes** page.
3. Click **Change 1 File**, or **Change … Files**.

| Entry                | Change                                                           |
| -------------------- | ---------------------------------------------------------------- |
| **unused input**     | Its lines and its function argument are removed from `flake.nix` |
| **second copy**      | A `follows` line is added, so the input uses the copy you have   |
| **repeated package** | The second entry is removed from the list                        |
| **dead code**        | deadnix removes it                                               |
| **improvement**      | The expression is replaced with the one statix suggests          |
| **no effect**        | The setting is removed, and a set that would be empty            |

If `flake.nix` changes, `nix flake lock` runs afterwards. It removes or adds only
what the change needs and updates no other input. If it fails, `flake.nix` and
`flake.lock` get their old content back. A file that was edited after the diff
was made is left alone, and so are the others.

The changes are not committed. To undo them, use git, for example
`git restore flake.nix flake.lock`. That also drops other uncommitted changes in
these files.

DrakeFlake compares the packages within each of these options:

- `environment.systemPackages`
- `users.users.<user>.packages`
- `home.packages`
- `home-manager.users.<user>.home.packages`

A package that is listed for two users, or for the system and for a user, is not
a repeated package. Two files are only compared for the packages of the selected
host or home, `environment.systemPackages` or `home.packages`.

A repeated package is only fixed when both entries are in the same file. If the
other one is in another file, the entry names it and has no **Fix** button,
because a host that imports only one of the files would lose the package.

These entries are not compared:

- Entries of two lists when one of them is under a condition, such as `lib.mkIf`
  or `lib.optionals`. Within one such list a repeated package is found.
- Entries of two lists with different priorities, for example when one of them is
  inside `lib.mkForce`. Nix drops the list with the lower priority.
- Names below a `with` other than `with pkgs;`, and names that the file binds
  itself, for example in a `let`.

An entry without a **Fix** button has to be changed by hand. Click the file name
to open the place in your editor.

## Find settings without effect

Click **Find Settings Without Effect** to look for settings in your files that can
go. This evaluates the selected host several times and takes from a few seconds to
some minutes, so it does not run with **Check for Leftovers**. Once you have searched, every
later check searches again.

| Text                                                  | Meaning                                                                  |
| ----------------------------------------------------- | ------------------------------------------------------------------------ |
| … has this value by default                           | The default of the option is the value you set                           |
| … is the same without this setting, because of a file | Another file sets the same value, or what the line adds is empty         |
| … is overridden by a file                             | The other file sets the option with a higher priority, as `mkForce` does |

If two of your files set the same value, only one of them is listed.

![Removing a setting that has its default value](images/without-effect.png)

A comment on the line of the setting is removed with it. A comment above the line
stays. The entry says so in both cases.

Before you see the diff, DrakeFlake evaluates every host of the flake, with and
without the settings, and compares the derivations of the two systems. Home
configurations and nix-darwin hosts of the flake are evaluated as well. Nothing is
built. The revision and the store path of the flake are the same on both sides, so
a system that contains them can be compared too.

- If a host would change, the setting stays, and the review and the Console name
  the setting and the host.
- If a host cannot be evaluated, no setting is removed.
- The review takes longer in a flake with many hosts.
- The nodes of a Colmena hive are not evaluated. They count as the hosts of the same
  name in `nixosConfigurations`. If a node has no such host, no setting is removed.
- If you are not allowed to write a file, the **Fix…** button of its settings is
  disabled and the entry says why.

These settings are not listed:

- `system.stateVersion`, `home.stateVersion`, `networking.hostName`, `assertions`
  and `warnings`
- settings in `flake.nix`
- settings below a condition such as `lib.mkIf`, and values that are computed, for
  example from `config` or a `let`
- settings with a comment inside their value
- parts of a set, for example one user in `users.users`
- settings of Home Manager users in a system whose nixpkgs is too old to show
  where they come from

A default can change with an update of nixpkgs. If you set a value on purpose and
want to keep it whatever the default becomes, leave the setting in place.

## Before you remove an input

- An input counts as unused when no file mentions its name. A module that passes
  all of `inputs` on, for example to `builtins.attrValues`, uses it without
  saying so. Rebuild before you commit.
- An input that a second copy could follow is not listed as unused. If you do not
  want the `follows` line, remove the input by hand.
- A second copy can be there on purpose. With its own `nixpkgs`, an input gets
  the versions it was tested with and can use its binary cache. With `follows`,
  you download and build less twice, but its packages may have to be built on your
  computer.

## Related

- [Flake inputs](inputs.md)
- [Upgrade Assistant](upgrade.md)
- [Generations, cleanup and actions](maintenance.md)
