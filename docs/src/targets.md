# Targets

A target is a flake together with a host and an output file, saved under a
name, for example one for your own machine and one for a flake with servers. The
host can also be an entry of `homeConfigurations`, see
[Home Manager on its own](home-manager.md#home-manager-on-its-own).
One target is loaded at a time, and every page shows that target. The target
you used last loads at the next start.

## Add a target

1. Open **Settings** → **System** and click **Add Target…**.
2. Enter the folder of the flake, or pick it with **Browse…**. The name of the
   folder becomes the name of the target. You can type another name (up to 40
   characters). Two targets cannot have the same name.
3. **Host** can stay empty. DrakeFlake then picks the host when it loads the
   flake. For a home, enter its full name, for example `alice@alpha`.
4. **Output file** can stay empty for `drakeflake.nix` next to `flake.nix`.
5. Click **Add**.

Adding a target does not load it. The first load evaluates the flake, because
there is no cache for it yet. Later switches reuse the cache unless the flake
has changed.

## Switch

- The arrow next to the name DrakeFlake, at the top of the sidebar, opens
  a menu with the targets. The loaded one is marked. None is marked while the
  environment (`DRAKEFLAKE_FLAKE` or `DRAKEFLAKE_HOST`) loads another flake or host. In a narrow window the sidebar only
  shows icons and has no room for the arrow, so use the shortcut.
- With more than one target, each page shows the loaded one in its toolbar.
  Click it for the same menu.
- <kbd>Ctrl+Shift+T</kbd> opens the menu. <kbd>Ctrl+Alt+1</kbd> to
  <kbd>Ctrl+Alt+9</kbd> load the first nine targets in the order of the menu. On
  a Mac use <kbd>⌘</kbd> instead of <kbd>Ctrl</kbd>.
- **Open Target** in the tray menu switches the open window to that target, or
  starts DrakeFlake with it when no window is open.

The open page stays open and shows the new target. Details of an option or a
package close. A value that you typed but did not stage stays with its target,
and is there again when you switch back. On the
[Fleet](fleet.md) page the Overview opens when the new flake has no hive.

While something runs, for example a rebuild or a deploy, DrakeFlake refuses to
switch and names what is running.

When there are changes that are not saved, DrakeFlake asks first:

| Button              | What happens                                                                               |
| ------------------- | ------------------------------------------------------------------------------------------ |
| **Save and Switch** | Writes the files without a rebuild. If that fails, the target stays and the Console opens. |
| **Keep as Draft**   | Switches. The changes are there again when you switch back.                                |
| **Discard**         | Drops the changes and switches.                                                            |
| **Cancel**          | Stays.                                                                                     |

**Save and Switch** is disabled while the types of the values are checked, and
when a value does not match its type. When you stage another change before the
files are written, DrakeFlake asks again.

## Edit, order and remove

Each target in **Settings** → **System** has these controls:

- **Tray checks**: the tray checks this flake for updates and tracked pull
  requests. It also watches the files of the flake when **Flake changes:** is
  on in [Update notifications](settings.md#update-notifications). **Tray
  checks** is on for the first target and off for the targets you add. With
  several targets, the tray puts the name in front of what it found, for
  example "Servers: nixpkgs".
- The arrows move a target, which also changes its number for
  <kbd>Ctrl+Alt</kbd>.
- **Edit** changes the name, flake, host and output file. The loaded target only
  takes a new name there. Change the rest under
  [System](settings.md#switch-to-another-flake-or-host).
- **Remove** forgets the target and deletes its cache under
  `~/.cache/drakeflake/`. The flake is not touched. The loaded target cannot be
  removed, so switch to another one first.

> **Note:** Node checks from the tray have their own switch for each hive, see
> [Checks from the tray](fleet.md#checks-from-the-tray).

## Related

- [Settings](settings.md#the-configuration-file)
- [Fleet](fleet.md)
- [Update notifications in the tray](inputs.md#update-notifications-in-the-tray)
