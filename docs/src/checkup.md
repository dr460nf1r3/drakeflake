# Check-Up

The **Check-Up** page lists leftovers in the Nix files of your flake: inputs
nothing uses, inputs with their own copy of another one, packages listed twice,
dead code and expressions that can be written better. Most entries have a fix, which you see as
a diff before a file is changed.

![The Check-Up page with the diff of two fixes](images/checkup.png)

The check runs when you open the page. After an edit in another program, click
**Check**. With **Show** you choose one kind of entry.

| Label                | Meaning                                                                           | Found by                                        |
| -------------------- | --------------------------------------------------------------------------------- | ----------------------------------------------- |
| **unused input**     | No Nix file of the flake mentions the input                                       | DrakeFlake                                      |
| **second copy**      | An input has its own locked copy of an input you have, for example `nixpkgs`      | DrakeFlake                                      |
| **repeated package** | The configuration lists a package twice                                           | DrakeFlake                                      |
| **dead code**        | A binding, an argument or an import is never used                                 | [deadnix](https://github.com/astro/deadnix)     |
| **improvement**      | A shorter or clearer way to write the same, for example `inherit` or no `== true` | [statix](https://github.com/oppiliappan/statix) |

deadnix and statix only run when they are installed. A message on the page names
the missing ones, and its buttons open them in [Packages](packages.md). statix
follows the `statix.toml` of your flake.

Files that DrakeFlake generates are not listed, because the next change would
write them again. Files that git ignores are left out.

## Fix an entry

1. Click **Fix…** on an entry, or **Fix All…** for everything in the list that
   can be fixed. deadnix only fixes whole files, so its button is
   **Fix This File…**.
2. Read the diff of every file on the **Review Fixes** page.
3. Click **Change 1 File**, or **Change … Files**.

| Entry                | Change                                                           |
| -------------------- | ---------------------------------------------------------------- |
| **unused input**     | Its lines and its function argument are removed from `flake.nix` |
| **second copy**      | A `follows` line is added, so the input uses the copy you have   |
| **repeated package** | The second entry is removed from the list                        |
| **dead code**        | deadnix removes it                                               |
| **improvement**      | The expression is replaced with the one statix suggests          |

If `flake.nix` changes, `nix flake lock` runs afterwards. It removes or adds only
what the change needs and updates no other input. If it fails, `flake.nix` gets
its old content back. A file that was edited after the diff was made is left
alone, and so are the others.

The changes are not committed. To undo them, use git, for example
`git restore flake.nix flake.lock`. That also drops other uncommitted changes in
these files.

A repeated package is only fixed when both entries are in the same file. If the
other one is in another file, the entry names it and has no **Fix** button,
because a host that imports only one of the files would lose the package. Lists
under a condition, such as `lib.mkIf` or `lib.optionals`, are not compared. The
same goes for names below a `with` other than `with pkgs;`, and for names that the
file binds itself, for example in a `let`.

An entry without a **Fix** button has to be changed by hand. Click the file name
to open the place in your editor.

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
