# KRunner

On KDE Plasma, KRunner finds the options, packages and pages of DrakeFlake. It
searches the [target](targets.md) that is loaded in the app, and opens the
result in the DrakeFlake window. If no window is open, DrakeFlake starts.

## Before you start

- DrakeFlake must be installed in your system or user packages. With `nix run`
  KRunner does not find the plugin. **Settings** → **Integrations** → **KRunner**
  says whether it is installed.
- After the installation, log out and log in again.
- The plugin is on by default. To turn it off, open **System Settings** →
  **Search** → **Plasma Search**.
- Load the target in DrakeFlake once. KRunner reads what the app has cached and
  evaluates nothing, so it has no results before the first evaluation.

## Search

| Query            | Finds                                                                           |
| ---------------- | ------------------------------------------------------------------------------- |
| `nix firefox`    | Options of the system and of Home Manager, packages and pages of the app        |
| `nixopt openssh` | Options only                                                                    |
| `openssh`        | Up to six options, packages and pages with a matching name, below other results |

A search without `nix` or `nixopt` needs at least three letters. It finds a
package whose name starts with the text, an option when the text is one part of
its name, and a page whose title starts with the text. Use a prefix to search
the descriptions too.

The line below the name shows the value of an option or the version of a package,
followed by the description. An option of Home Manager also names its user.
Results are always in English.

The values are those of the last evaluation. If the files of the flake have
changed since then, open DrakeFlake to load the new ones.

## Results

- <kbd>Enter</kbd> opens the details of the option or package, or the page.
  When the name no longer exists in the loaded target, the search page opens
  with the name filled in.
- **Copy Name** copies the name of an option or package. It needs the clipboard
  of Plasma (Klipper).

For a home on its own, the pages that need a whole system are not found.

Opening a result only shows a page. During the setup assistant DrakeFlake
ignores the request.

## No results from DrakeFlake

1. Check **Settings** → **Integrations** → **KRunner**. If it says "Not installed",
   add the package as described in
   [Installation](installation.md#install-it-system-wide).
2. Check that DrakeFlake is turned on under **Plasma Search**.
3. Open DrakeFlake and wait until the options are loaded.
4. Read `~/.local/state/drakeflake/drakeflake-krunner.log`.

The search uses its own file, `krunner.tsv`, in the cache of the target under
`~/.cache/drakeflake/`. You can delete it. The next search makes it again.

## Related

- [Searching and changing options](options.md)
- [Packages](packages.md)
- [Privacy and security](security.md)
