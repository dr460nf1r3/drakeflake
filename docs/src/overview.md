# Overview and search

The app opens on the **Overview**. From here you can see which system you
manage, search everything the app knows and jump to the main sections.

The top of the page shows:

- the host (or **No system selected** before you pick one in the
  [setup assistant](setup.md)),
- the running generation with its NixOS or nix-darwin version, if the host is
  this machine. A system that runs until the next reboot is no generation, and
  the page says so,
- the folder of your system flake.

If the system could not be loaded, for example because the folder of the flake is
gone, the page says why. **Open Settings** and **Setup Assistant…** lead to the
places where you choose another folder.

Until you took or declined it, a card offers the [tour of the app](tour.md).

If a word is new to you, click the question mark behind it or look it up in the
[glossary](glossary.md).

![The Overview](images/overview.png)

If the remote branch of your flake has commits that are not here yet, a message
says how many. **Show Commits** opens the [History](applying.md#fetch-and-pull)
page. The Overview itself does not fetch.

## Search everything

1. Start to type, for example `ssh` or `firefox`. On the Overview the text goes
   to the search field by itself and replaces what was there. <kbd>Ctrl+F</kbd>
   and a click work too. The other pages with a search field do the same. The
   field is empty again when you come back to the Overview.
2. A list opens below the field as soon as something matches. It is grouped by
   where the hits come from. Each group shows its three best hits.
3. Open a hit with the mouse or the keyboard (see
   [Open a hit](#open-a-hit)).

If nothing matches, the list says **Nothing found for “…”.**

You do not have to know the name of an option. Type what you want to do in
English, for example `make my laptop battery last longer`. At the top of the
list, **Recipes** then shows the [recipes](recipes.md) that fit, and **By Task**
up to three options with the words that led to them. Opening one of them shows
its details and changes nothing.

![Searching for a goal instead of a name](images/overview-task.png)

### What the search finds

| Group                                               | What it finds                                                                                                                                                                                                                                                                                   |
| --------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Recipes**                                         | The goals on the [Recipes](recipes.md) page, by their title, description or other words, for example "games". Parts of words are enough, in any order. Recipes that do not work with your configuration or computer come last and say why. **Show All …** lists the rest below the first three. |
| **Pages**, **Actions**, **Settings**                | The sections of the app, things to do (such as **Rebuild and Switch** or **Update All Inputs**) and the fields of the Settings page. Other words work too, for example "rollback" finds Generations.                                                                                            |
| **By Task**                                         | Options for common tasks, described in your own words. The list of tasks is part of the app, so not every task has a hit. For a name with a dot, such as `services.tlp`, the group is a single line. Click **Show … Suggestions** to see them.                                                  |
| **NixOS Options** (**nix-darwin Options** on a Mac) | The same search as on the Options page, with the current value or the default. If no option has every word, the heading ends with **Some Words Match** and the hits have at least one of the words.                                                                                             |
| **Set in Your Flake**                               | Options your own files set, with the file.                                                                                                                                                                                                                                                      |
| **In Your Flake's Files**                           | Attributes, strings and references such as `pkgs.firefox` in your flake's `.nix` files, with file and line. Nested sets are found by their full path (`services.openssh.enable`). Comments are not searched. This group appears a moment after the others.                                      |
| **Home Manager · user**                             | The options of the user chosen on the Home Manager page. Only when the host uses Home Manager, once its options are loaded.                                                                                                                                                                     |
| **Packages**                                        | The same search as on the Packages page.                                                                                                                                                                                                                                                        |
| **Programs**                                        | Packages that provide a program of that name. This group appears a moment after the other hits.                                                                                                                                                                                                 |
| **Inputs**, **Generations**, **History**            | Flake inputs by name or source, generations by number, date, NixOS version or kernel, and earlier applies by date or what they changed.                                                                                                                                                         |

> **Note:** The **Programs** group needs the nix-index database and
> `nix-locate` on your `PATH` (see
> [Search by command](packages.md#search-by-command)). The Overview never
> downloads or builds them.

An option value of `true` is shown in colour. The value is always written out as
well. Under **By Task**, a tag says whether the option belongs to NixOS or to
Home Manager when the host has both.

To see more than the three best hits, click the link in the heading of a group:
**All … in Options** (or **All … in Packages**, **All … in Functions**,
**All … in Configured**, **All … in Home Manager**). It opens that section with
the same search. With the keyboard, press <kbd>↑</kbd> until the heading is
highlighted, then press <kbd>Enter</kbd>. Only headings with a link
can be highlighted.

![Searching everything for ssh](images/overview-search.png)

### Open a hit

| Key              | What it does                                                        |
| ---------------- | ------------------------------------------------------------------- |
| <kbd>↓</kbd>     | Highlight the next hit or group heading                             |
| <kbd>↑</kbd>     | Highlight the previous hit or group heading                         |
| <kbd>Enter</kbd> | Open the highlighted hit, or the full list of the highlighted group |
| <kbd>Esc</kbd>   | Close the list                                                      |

Clicking a hit opens it too. What happens depends on the hit:

- An option opens its details next to the list, which shows the same search with
  the option marked.
- A package or function opens its details next to the list.
- An input, generation or history entry opens its section.
- A hit in **In Your Flake's Files** opens the file in your editor.
- The other actions open the page that does it. For example **Check Inputs for Updates** opens Inputs, and **Setup Assistant** opens the setup assistant.

> **Warning:** A rebuild (**Rebuild and Switch** and the like) or
> **Update All Inputs** runs right away, like its button elsewhere. A rebuild
> changes your running system. **Update All Inputs** rewrites `flake.lock`. The
> output shows in the **Console**. To go back after a rebuild, see
> [Generations, cleanup and actions](maintenance.md).

## Go to a section

Below the search are twelve tiles. Sections with data to show come first, and
others fill the free places. Click a tile to open its section. The sidebar lists
every section.

| Tile                  | What it shows                                                                                                                                                  |
| --------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Options**           | The number of options                                                                                                                                          |
| **Home Manager**      | The Home Manager user, or **Not set up on this host**                                                                                                          |
| **Packages**          | The number of installed packages                                                                                                                               |
| **Generations**       | The running generation. For another host it says **Of this machine**. Hidden for a host of another kind than this machine (for example a NixOS host on a Mac). |
| **Recipes**           | Leads to the [recipes](recipes.md), which set up everything for one goal                                                                                       |
| **Inputs**            | The number of inputs, or how many updates are available once they were checked on the [Inputs](inputs.md) page                                                 |
| **Upgrade Assistant** | How many settings must change for the newest inputs. A click opens the [Upgrade Assistant](upgrade.md) and starts that check if it has not run yet.            |
| **Pull Requests**     | The number of [tracked pull requests](pull-requests.md), or how many only wait for an update of the input                                                      |
| **Fleet**             | How many nodes need a look. Only for a flake with a [colmena hive](fleet.md).                                                                                  |
| **Changes**           | The number of staged changes, **Saved, not applied**, when the saved ones start or end, or **Nothing staged**                                                  |
| **Vulnerabilities**   | The number of packages with [known vulnerabilities](vulnerabilities.md). Only after a scan.                                                                    |
| **Documentation**     | Leads to this documentation                                                                                                                                    |

**Functions**, **Check-Up**, **History** and **Installed** take the places that
are left.

While options and packages are still loading, their tiles show a spinner. The
**Inputs**, **Upgrade Assistant**, **Pull Requests**, **Vulnerabilities** and
**Changes** tiles are highlighted when there is something to do.

## Related

- [Searching and changing options](options.md)
- [Packages](packages.md)
- [Reviewing and applying](applying.md)
- [Flake inputs](inputs.md)
