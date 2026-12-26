# Dev shells

A dev shell brings the tools of a project together without installing them on
the system. It is described in the `flake.nix` of the project, and the tools are
in the `PATH` only while the shell is open. The **Dev Shells** page lists the dev
shells of a project, opens them in a terminal and creates the files of a new
project.

> **Warning:** Reading the shells of a project evaluates its Nix code. Opening a
> shell builds it and runs its commands as your user. Only add folders of
> projects you trust.

## Choose a folder

The page starts with the flake that is loaded, if it is a local folder. To add
another project, click **Add Folder…** and choose its folder. DrakeFlake
remembers the folder and shows it again after a restart. Nothing in a remembered
folder is read until you choose it from the list. The button next to the list
takes the folder out of it. The files of the project stay.

DrakeFlake does not search your home folder for projects.

If the folder is in a git repository, Nix only sees files that git knows. If the
shells cannot be read because `flake.nix` is not tracked, run
`git add flake.nix` in the folder and click **Refresh**.

If the folder is not in a git repository, Nix copies all of it to the store when
it reads the shells, with build output and any secret in it. Every user of the
computer can read the store. The page asks before the first read. Click
**Read Anyway** to continue, or run `git init` and `git add flake.nix` in the
folder first.

## Open a shell

Each shell is listed with the names and versions of its packages. A shell with
the label **runs commands at the start** has a `shellHook`. To open a shell,
click **Open Terminal**. This runs `nix develop` in the folder of the project.
The first start downloads the packages, or builds those that no binary cache
has, so it can take a while. If the flake asks for its own Nix settings, such as
another binary cache, Nix asks in that terminal whether to accept them.

Only shells for the platform of this computer are listed. The page says for how
many other platforms the flake has shells. If one shell cannot be evaluated, its
error is shown in its place, and the others can still be opened.

`shell.nix` files without a flake are not supported.

## Start a project

1. Click **Add Folder…** and choose the folder. It can be empty.
2. Click **New Shell…** and choose a template.
3. Search for more packages, and click the ones you want to add.
4. Click **Review…** and read the new files.
5. Click **Change 2 Files**.

| Template       | Packages                                               |
| -------------- | ------------------------------------------------------ |
| **Empty**      | None                                                   |
| **Rust**       | `cargo`, `rustc`, `clippy`, `rustfmt`, `rust-analyzer` |
| **Python**     | `python3`, `uv`                                        |
| **JavaScript** | `nodejs`, `pnpm`                                       |
| **Go**         | `go`, `gopls`                                          |
| **C and C++**  | `cmake`, `ninja`, `gdb`                                |
| **Java**       | `jdk`, `gradle`                                        |

DrakeFlake writes a `flake.nix` with one shell named `default`, and an `.envrc`
for direnv. Then it runs `nix flake lock` in the folder. The `flake.nix` belongs
to you from then on. DrakeFlake has no state in it and only changes it when you
add or remove a package on this page.

The project uses the same nixpkgs as the loaded system, locked to the same
revision, so both share their packages in the store. This needs an input named
`nixpkgs` that comes from GitHub or a channel. Without one, or without a loaded
system, the project uses `nixos-unstable`. To update it later, run
`nix flake update` in its folder.

**Create a git repository** runs `git init` in the folder before the files are
written. It is on for an empty folder. Nothing is committed.

If the folder has a `flake.nix` already, DrakeFlake does not add a shell to it.
**New Shell…** then shows the lines to paste into the `outputs` of the file.
They need `nixpkgs` in the arguments of `outputs`. **Copy** takes them to the
clipboard, and **Open flake.nix** opens the file in your editor.

## Change the packages of a shell

Click **Add Package…** on a shell and choose a package, or use the button behind
a package to remove it. The change of `flake.nix` is shown as a diff before it
is written.

The search shows the nixpkgs of the loaded system. The nixpkgs of the project
can have another version of a package, or lack it. For that reason the shell is
evaluated after the change. If that fails, the page shows the error and
**Undo** puts the old file back.

This works for a shell that calls `mkShell` or `mkShellNoCC` with a plain list
in `packages`. For any other form the page says why the list cannot be changed.
Packages that come from another place, such as `buildInputs`, are shown but
cannot be removed here.

## Load a shell with direnv

[direnv](https://direnv.net) opens the shell when you enter the folder in a
terminal and closes it when you leave. To turn it on, set
`programs.direnv.enable`. The [Actions](maintenance.md#actions) page recommends
it while it is off. Open a new terminal after the change.

direnv only loads a folder that was allowed. If direnv is installed, the dialog
of a new shell has the option
**Let direnv load the shell when you enter the folder**. It is off by default.
With it, DrakeFlake runs `direnv allow` after the files are written and the
shell was evaluated without an error. To allow the folder later, read its
`.envrc` and run `direnv allow` there.

> **Warning:** An allowed `.envrc` runs each time you enter the folder. An
> `.envrc` that was in the folder before is shown, but DrakeFlake neither changes
> nor allows it.

direnv keeps its links in the folder `.direnv` of the project. git shows that
folder as new, unless you add `.direnv` to the `.gitignore` file.

## Cleanup

A shell of direnv has a link that keeps its packages in the store. The
[Cleanup](maintenance.md#cleanup) page lists these shells with their size. A
cleanup removes them, unless **Keep dev shells of direnv** is on. A shell that was
opened with **Open Terminal** has no link, so any cleanup can remove its
packages. The next start downloads them again.

## Related

- [Packages](packages.md)
- [Generations, cleanup and actions](maintenance.md)
- [Privacy and security](security.md)
