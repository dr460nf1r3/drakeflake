# Upgrade Assistant

Options of NixOS and Home Manager are renamed or removed over time. The
**Upgrade Assistant** page lists the ones your configuration still uses, with the
new name and the file to change. It also lists new options that belong to
something you already use.

![Renamed options with their new names and files](images/upgrade.png)

1. Under **Check with**, choose the inputs to evaluate your configuration with.
2. Select **Check for Changed Options**.

| Check with         | Evaluates your configuration with                                    |
| ------------------ | -------------------------------------------------------------------- |
| **Current inputs** | the revisions in `flake.lock`                                        |
| **Newest inputs**  | the newest revision of every input, as after **Update All**          |
| **Release …**      | the next release, for example `nixos-26.05` instead of `nixos-25.11` |

The last entry is only there when an input follows a release branch or channel.
Your flake and `flake.lock` are not changed by a check.

The page shows the result for the chosen inputs only. It is empty after you choose
others, until you check again.

## Result

Entries with a red label stop the build. The others still work, but only until
the old name is removed from nixpkgs.

| Label                         | Meaning                                                             |
| ----------------------------- | ------------------------------------------------------------------- |
| **renamed**                   | The same value works under the new name                             |
| **replaced**                  | The new option takes another type, so the value has to be rewritten |
| **removed**                   | The option has no effect. The text says what to use instead         |
| **unknown option**            | No module declares the option                                       |
| **warning**, **failed check** | Any other message of a module                                       |

Nix stops at the first unknown option. Change it and check again, because there
can be more.

## New options

The **New Options** list is below the changes. It covers the system and every
Home Manager user on the host. An option is listed for one of these reasons:

| Reason                   | Example                                                                             |
| ------------------------ | ----------------------------------------------------------------------------------- |
| **You use …**            | a new `programs.git` option while you set `programs.git.enable`                     |
| **You have … installed** | a new `programs.claude-desktop` module while `claude-desktop` is in `home.packages` |
| **Related to …**         | a new `programs.claude-desktop` module while you use `programs.claude-code`         |

A new module is one entry with its `enable` option and the number of its other
options. Of `home.packages` only the first 200 packages are compared.

With **Newest inputs** or **Release …** the list has what the update would add.
Those options can only be copied, because your flake does not know them yet. With
**Current inputs** it has what the last update added, and **Show the Option**
opens an entry. DrakeFlake keeps the older list when it loads the flake after an
update, so there is nothing to compare before the first one or after
**Rebuild Caches**.

## Changing the options

- For an option in the file DrakeFlake generates, select **Stage the New Name**.
  Value, priority and host are kept. Then apply it on the
  [Changes](applying.md) page. The button is only there after a check with the
  current inputs, because the new name may not exist before the update.
- For a **renamed** option in a file of your own, select
  **Rename in My Files…**. To rename all of them at once, select
  **Rename All in My Files…** in the toolbar. Both are hidden when only the
  generated file has the old names.
- For any other entry, select the file name to open it in your editor. The value
  has to be written again, which the app cannot do for you.

### Rename options in your own files

1. Select **Rename in My Files…** or **Rename All in My Files…**.
2. Read the diff of each file. **Used by:** lists the hosts that import it.
3. Select **Change 1 File**, or **Change 2 Files** and so on.

> **Warning:** This writes to files you wrote yourself. To take the change back
> later, use git, for example `git restore configuration.nix`. That also drops
> other uncommitted changes in the file.

Only the name changes. An entry that cannot be renamed is named above the diffs
with the reason, for example when the option is set in more than one place of a
file. The other entries are renamed. A file that was edited after the diff was
made is left alone, and so are the others.

Afterwards the app evaluates the new options. If a value is not the same as
before, a message says so and offers **Undo**. Then the page checks again. The
files are not committed.

To move to a new release, change the branch in `flake.nix` yourself. Check with
the release first, fix what is listed as removed, then update.

## Checks from the tray

Turn on **Renamed or removed options, from one check a day**
under **Settings** → **Notifications**. Once a day the tray checks every
[target](targets.md) with **Tray checks** on, as **Newest inputs** does here, but
without the new options. The menu shows the number of settings to change, and a
notification names the ones the last check did not have.

The line stays until the next check. Select **Check for Changed Options** with **Newest inputs** on
this page to update it right away.
