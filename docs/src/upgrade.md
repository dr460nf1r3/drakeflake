# Upgrade Assistant

Options of NixOS and Home Manager are renamed or removed over time. The
**Upgrade Assistant** page lists the ones your configuration still uses, with the
new name and the file to change. It also lists new options that belong to
something you already use.

![Renamed options with their new names and files](images/upgrade.png)

1. Under **Check with**, choose the inputs to evaluate your configuration with.
2. Select **Check**.

| Check with         | Evaluates your configuration with                                    |
| ------------------ | -------------------------------------------------------------------- |
| **Current Inputs** | the revisions in `flake.lock`                                        |
| **Newest Inputs**  | the newest revision of every input, as after **Update All**          |
| **Release …**      | the next release, for example `nixos-26.05` instead of `nixos-25.11` |

The last entry is only there when an input follows a release branch or channel.
Your flake and `flake.lock` are not changed by a check.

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

With **Newest Inputs** or **Release …** the list has what the update would add.
Those options can only be copied, because your flake does not know them yet. With
**Current Inputs** it has what the last update added, and **Show the Option**
opens an entry. DrakeFlake keeps the older list when it loads the flake after an
update, so there is nothing to compare before the first one or after
**Rebuild Caches**.

## Changing the options

- For an option in the file DrakeFlake generates, select **Stage the New Name**.
  Value, priority and host are kept. Then apply it on the
  [Changes](applying.md) page. The button is only there after a check with the
  current inputs, because the new name may not exist before the update.
- For an option in another file, select the file name to open it in your editor.
  DrakeFlake does not rewrite files it did not generate.

To move to a new release, change the branch in `flake.nix` yourself. Check with
the release first, fix what is listed as removed, then update.

## Checks from the tray

Turn on **Settings the newest inputs rename or remove, from one check a day**
under **Settings** → **Update Notifications**. Once a day the tray checks every
[target](targets.md) with **Tray checks** on, as **Newest Inputs** does here, but
without the new options. The menu shows the number of settings to change, and a
notification names the ones the last check did not have.

The line stays until the next check. Select **Check** with **Newest Inputs** on
this page to update it right away.
