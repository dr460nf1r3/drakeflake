# Searching and changing options

Use the **Options** page to find any option of your host (NixOS or nix-darwin),
see its current value and stage a new one. The buttons at the top
of the page switch between three views:

| View           | Shows                                                      |
| -------------- | ---------------------------------------------------------- |
| **List**       | Search results with filters                                |
| **Tree**       | Every option, including defaults, by its place in the tree |
| **Configured** | Only the options that your configuration sets              |

**View → Option Views** in the menu opens the last two directly.

## Before you start

- Select a system. Without one, the page shows **No system selected** and an
  **Open Settings** button. See [Settings](settings.md#flake-and-host).
- On the first start, the app builds an option index from your system flake.
  This can take a minute. Afterwards the index is cached and only rebuilt when
  your flake changes. While it builds, the page shows
  **Loading options…**.
- On a nix-darwin host, some NixOS features are left out. See
  [nix-darwin systems](darwin.md).

If the page shows **Could not load the options**, see
[Troubleshooting](troubleshooting.md).

## Find an option

1. Open **Options**.
2. Type into the search field, for example `openssh`. The list shows the options
   that have each word in their name or description.
3. Read the results. The best matches come first. The line under the filters
   shows how many options match, for example "12 matching options". Without a
   search it also says how many templates are hidden, see [Filters](#filters).
4. If the list ends with **Show More (… Left)**, click it for more results.

If no option has every word, the app searches again for options with at least one
of the words. The line under the filters then starts with "Nothing matches every
word". Words that few options have count more, but the hits can still be about
something else.

You can also type what you want to do in English, for example `blue light` or
`make my laptop battery last longer`. Up to three options that fit are listed
above the others under **By Task**, with the task and the words that led to it.
They come from a list of common tasks that is part of the app, and only options
that your system has are shown. The filters do not apply to them. If you type a
name with a dot, such as `services.tlp`, they are folded into the button
**Show … Hits by Task**.

![Options by task for the word battery](images/options-task.png)

If there is a [recipe](recipes.md) for what you typed, for example
`play steam games`, it is one of the three hits and a click opens its page. A
recipe that needs an option your system does not have is left out.

While the app still evaluates the current values, the count line adds
"current values are still being evaluated". Values and the
**Set in my configuration** filter appear when that is done.

![Searching options for openssh](images/options-search.png)

Each row shows the option name, the start of its description and these tags:

| Tag                            | Meaning                                            |
| ------------------------------ | -------------------------------------------------- |
| type, for example `boolean`    | The option's type                                  |
| `= …`                          | Its current value, once values are evaluated       |
| **set in your configuration**  | Your own configuration sets it                     |
| **set by a module**            | A module sets it. Open the option to see its value |
| **managed**                    | The generated file sets it                         |
| **staged** or **staged reset** | You have a change for it that is not applied yet   |
| **read-only**                  | It cannot be set                                   |

To re-evaluate options and values, click **Refresh** at the top.

### Filters

- **All areas**: limit the list to one area, such as `services` or `boot`.
  Type into **Filter area** to find an area. The number after each area
  counts its options.
- **Set in my configuration**: show only options your own files define. It
  becomes available once the current values are evaluated.
- **Include `<name>` templates**: also show options of named entries, such as
  `users.users.<name>.shell`. Click **Edit Entries…** in such a row to set the
  option for one entry (see [Named entries](#named-entries)).

If you type the full name of an option inside an entry, for example
`users.users.alice.shell`, the search offers that name first. The entry does not
have to exist yet.

For keys that work in the filter pickers, see
[Keyboard](introduction.md#keyboard).

If nothing matches, the page shows **No matching options**. Try fewer or
different words, or click **Clear Search and Filters**.

## Browse all options as a tree

The **Tree** view shows every option, including defaults, as an expandable
tree.

- The tree is built the first time you open the view, in the background.
  Until it is ready the page says **Building the tree…**. After that it
  updates by itself when the options or their values change.
- All folders start closed. Click a folder to open it in place.
- The [filters](#filters) work as in the list. A tree limited to an area or to
  your configuration starts open.
- **Collapse All** and **Expand All** close or open every folder at once.
- Click an option to open its details.
- Each row shows the current value once it is evaluated, else the declared
  default. Until the values are ready, a banner says so. Options your own files
  define get a **set in your configuration** tag.
- The search field lists the best matches across the whole tree with their
  descriptions. The line below it says how many options match.
- **Edit Entries…** stands next to options with
  [named entries](#named-entries).
- The options of Home Manager have a tree of their own on the
  [Home Manager](home-manager.md) page.
- **Refresh** re-evaluates options and values.

## Read an option's details

Click an option to open its details next to the list. The example below shows
`services.openssh.enable`.

![Details of services.openssh.enable](images/option-details.png)

The page shows:

- the full name and type
- tags:
  - **set in your configuration**: your own files set it
  - **managed**: the generated file sets it
  - **staged** or **staged reset**: a change waits on the **Changes**
    page. A second tag sums up its settings when they are not the defaults,
    for example "Force · only on laptop".
  - **read-only**: you cannot set it
  - **template**: each named entry has its own value. Click **Edit Entries…** to
    set it.
- the description
- **Current Value**: the value your configuration evaluates to. It is evaluated
  when you open the option, and shows **Evaluating your configuration…** until
  then. If that fails, you see the error and a **Try Again** button. If
  the value was not evaluated, click **Evaluate Current Value**.
- **Set in:**: the files of your configuration that set the option, with the
  line. Click one to open it in your editor (see
  [Where is this set?](#where-is-this-set)). A file of your own also has
  **Change in This File…** (see
  [Change a setting in your own file](#change-a-setting-in-your-own-file)) or
  **Edit the Expression…** (see
  [Edit an expression in your own file](#edit-an-expression-in-your-own-file)),
  and **Remove from This File…** (see
  [Remove a setting from your own file](#remove-a-setting-from-your-own-file)).
- **Default**, **Example** and **Declared In**: the option's documentation. For
  options from nixpkgs, **Declared In** links to the module on GitHub.

The buttons at the top:

- **Copy Name** copies the option name.
- **Refresh** evaluates the current value again.
- **Close** closes the page.

## Change an option

To change an option, fill in the **Change** section of its details page:

1. Choose how to enter the value under **Enter as:** (see
   [Enter as](#enter-as)).
2. Enter the value, for example tick **Enabled** for
   `services.openssh.enable`.
3. Optional: choose a **Priority:** (see [Priority](#priority)).
4. Optional: under **Applies to:**, limit the setting to this host (see
   [Applies to](#applies-to)).
5. Click **Stage**.

When staging worked, the details page shows the **staged** tag, the
option's row shows **staged** and the **Changes** entry in the sidebar counts
one more change.

> **Note:** Staging writes nothing. Your system changes only when you apply the
> staged changes on the **Changes** page (see
> [Reviewing and applying](applying.md)). Until then, **Unstage** drops the
> change.

To put the value into a file of your own instead, click **Write to My File…**. See
[Write a value to your own file](#write-a-value-to-your-own-file).

An option that takes a file with a password or token, for example one named
`passwordFile`, also has **Use a Secret…**. It sets the option to the path of a
secret from sops-nix. The button is hidden while **Only this host** is chosen,
because the path is staged for all hosts. See
[Secrets](secrets.md#use-a-secret).

Read-only and template options have no editor. The **Change** section
says **This option is read-only and cannot be set.** or points to
**Edit Entries…**, if the names of the entries can be listed.

If the option holds a password or another secret as text, a warning says that
the value ends in the Nix store, where every user of the machine can read it.

### Enter as

- **Value**: enter a plain value with an editor that fits the type:
  - a checkbox for booleans (**Enabled**)
  - a number field for numbers
  - a list to choose from for enumerations
  - a text field for strings and paths
  - one item per line for lists

  A list with an empty item or an item of several lines does not fit this
  field, which then starts empty. Use **Nix expression** for such a list.

  For package options, type the package attribute, for example `firefox` or
  `kdePackages.kate`. Options that can be `null` have an **Unset (null)** box.

- **Nix expression**: type any Nix expression. `config`, `lib` and `pkgs` are in
  scope, so you can write for example `config.networking.hostName + "-vm"`. The
  expression is written as typed (in parentheses). It is parsed and type-checked
  before saving.

  A relative path such as `./secrets.yaml` starts in the folder of the generated
  entry file, for example `drakeflake.nix`. If the setting ends up in a file of
  another folder, the path is adjusted so that it leads to the same file.

Options whose type has no simple editor (for example an attribute set such as
`{ foo = "bar"; }`) are always entered as a Nix expression. They are
syntax-checked before saving.

![Entering a list as a Nix expression](images/option-expression.png)

### Priority

NixOS merges the definitions of an option from all files of your configuration.
**Priority:** decides how the app's setting combines with yours. The choices
depend on the option.

| Priority        | What it does                                                    |
| --------------- | --------------------------------------------------------------- |
| **Override**    | Wins over your configuration (`lib.mkOverride 90`)              |
| **Default**     | Your configuration wins (`lib.mkDefault`)                       |
| **Normal**      | Same priority as your configuration. Different values conflict. |
| **Force**       | Wins over everything (`lib.mkForce`)                            |
| **Add (merge)** | Added to the items of your configuration                        |
| **Add first**   | Added before the other items (`lib.mkBefore`)                   |
| **Add last**    | Added after the other items (`lib.mkAfter`)                     |
| **Replace**     | Replaces what your configuration defines (`lib.mkForce`)        |

In a [specialisation](#specialisations) the priority is only offered for lists
and attribute sets. **Replace** is written as `lib.mkOverride 40` there.

If you do not choose one, the app picks:

- **Add (merge)** for lists and attribute sets
- **Override** for single values
- **Override** for a value of `null`
- **Normal** for a single value of a type without a simple editor (for example
  "string or signed integer") entered as a plain value

The hint next to the field explains the chosen priority.

With the three **Add** choices the field holds only what DrakeFlake adds. The
items that your configuration already sets are listed below the field and stay.
To drop one of them, choose **Replace**: the field then starts with all current
items. If you change the priority after you typed, your items stay in the field.

Enter one item per line. A list of names, such as packages, is separated by
spaces. The line below the field says which one applies.

If nothing but the default of the option is set, the field starts with the
default. A default no longer applies as soon as you set the option.

`nixpkgs.config` can only be added to your configuration. Another choice would
also drop the exceptions for
[unfree packages](packages.md#where-the-exceptions-go).

![Adding a port first with the Add first priority](images/option-priority.png)

### Applies to

If several hosts import the same generated file, you can limit a setting to
this host:

- **All hosts that import the file**: every host that imports the generated
  file gets the setting.
- **Only this host (…)**: the setting is written under
  `lib.mkIf (config.networking.hostName == "…")`, so other hosts importing the
  file ignore it.

"Only this host" needs the evaluated `networking.hostName` of your system, so it
becomes available a moment after the page opens. It is not offered for
`networking.hostName` itself.

![A setting limited to one host with the Force priority](images/option-host-scope.png)

### Specialisations

A specialisation is a named variant of a NixOS system. It has all normal
settings plus its own, is built together with the system, and you switch to it
without a rebuild. For example, `on-battery` can turn off services that a laptop
does not need on the road.

![A setting that applies only in the specialisation gaming](images/option-specialisation.png)

To set an option only in a specialisation:

1. Open **Applies to:** and choose **Specialisation …**, or
   **New specialisation…** for the first one.
2. For a new one, type a name such as `gaming` and click **Use Name**. A name
   starts with a letter. The rest is letters, digits, `-` and `_`.
3. Enter the value and click **Stage**.

The setting is written as `specialisation.gaming.configuration`. With a split
layout it goes into `specialisation.nix`. The option can have a normal value and
one per specialisation, and the page lists the others under "Also set in: …".

- A single value of the specialisation always wins, also over a normal value
  with **Force**.
- Items of a list or an attribute set are added to the normal ones. If the normal
  value is set with **Replace** in DrakeFlake, the items are added to that value.
- If an attribute set has the same key in both places with different values, the
  build fails with a conflict. Choose **Replace** in the specialisation and enter
  the whole set.
- A Nix expression reads `config` of the normal system, not of the
  specialisation.
- A specialisation applies to every host that imports the file. It cannot be
  limited to one host in the app.
- If your own files already have a specialisation with that name, the settings
  are added to it.

A specialisation exists as long as it has a setting or a package. When you
remove the last one, it is gone from the next generation.

After you apply, switch to it on the **Generations** page (see
[Switch to a specialisation](maintenance.md#switch-to-a-specialisation)).
nix-darwin has no specialisations, so they are not offered there.

### Stage, revert or remove

| Button                          | What it does                                                                                                                        |
| ------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| **Stage**                       | Puts the change into the list on the **Changes** page. Nothing is written yet.                                                      |
| **Revert**                      | Undoes your edits in the editor. Edits you neither stage nor revert are kept until the app closes, marked **not staged**            |
| **Unstage**                     | Drops the staged change                                                                                                             |
| **Remove from DrakeFlake File** | For an option the generated file already sets: stages its removal. The rest of your configuration then decides.                     |
| **Move to My Files…**           | For an option the generated file already sets: moves it to a file of yours. See [Move a setting](#move-a-setting-to-your-own-files) |
| **Write to My File…**           | Writes the typed value to a file of yours. Nothing is staged. See [Write a value](#write-a-value-to-your-own-file)                  |

> **Note:** **Remove from DrakeFlake File** only stages the removal. The tag
> **staged reset** appears. Click **Unstage** to keep the setting.

### Type checks

Values are checked twice:

1. While you type, the value is checked against the option type. An invalid
   value shows the reason, and **Stage** stays disabled.
2. After staging, the app checks the value against your configuration's option
   types in the background. The result appears under the buttons ("Matches the
   option type") and on the **Changes** page. You cannot apply changes while a
   staged value does not match its type.

If a staged value does not match, see
[Troubleshooting](troubleshooting.md).

![A value that does not match the option type](images/option-type-error.png)

## Named entries

Some options hold entries that you name yourself, such as the users in
`users.users`, the mount points in `fileSystems` or the sites in
`services.nginx.virtualHosts`. To see the entries of such an option, click
**Edit Entries…** in its row or on its details page.

The list shows the entries that your configuration, DrakeFlake or a staged change
sets. An entry of your own files comes with a link to the file. Entries that only
a NixOS module adds, for example the user `root`, are hidden until you choose
**All entries**.

![The options of a new user below users.users](images/entries.png)

If the entries cannot be evaluated, the page shows the error and a **Try Again**
button. You can still add an entry.

### Add or change an entry

1. Click **Add Entry…**, type the name and click **Continue**. To change an entry
   that exists, click its row instead.
2. Fill in the options. **Needed** comes first, then **Set** and **Often Used**.
   To find another option, use the search field or **Show … More Options**.
3. Optional: choose the hosts or the specialisation at the top. The form opens with
   the hosts the entry is saved for, or with **Different for each option**. Another
   choice of hosts applies to all values of the entry, also to the saved ones.
4. Click **Stage … Options**, or write the values to
   [your own file](#change-an-entry-in-your-own-file).

The arrow next to an option opens its description, default and example, and lets
you enter a Nix expression or choose a priority. For an option that has entries
of its own, such as `locations` of an nginx site, the form shows
**Edit Entries…**.

A new entry cannot be staged while a needed option has no value. For example, a
file system needs `device` and `fsType`. Some modules declare an option without a
default and never read it. In that case, use **Stage Anyway**. If the value was
needed after all, the build fails and names the option.

**Stage Empty Entry** adds the entry with the defaults of its module. Settings
of the same entry in your own files stay.

Values that you typed but did not stage are kept until the app closes. The entry
is marked **not staged**, and **Discard Input** drops the values.

### Change an entry in your own file

If one of your own files sets the entry, the form can write to that file. Under
each option that the file sets, **Set in …** names the file.

1. Type the new values.
2. If several of your files set the entry, choose one next to **Write to My
   File…**. By default, it is the file with most options of the entry. It takes
   the options that no file sets yet. The other options change in the file that
   sets them.
3. Click **Write to My File…**. All values are checked against their types.
4. Read the diff of each file, then click **Change 1 File**. For several files,
   the button shows their number.

> **Warning:** This writes to a file you wrote yourself. The change is not
> committed. To take it back later, use git.

![The file system / with a new type, and Write to My File below the form](images/own-entry.png)

After the write the app evaluates the options again, as for
[a single setting](#change-a-setting-in-your-own-file).

Some values cannot go to your file. The form names each of them with the reason
below the buttons. You can still stage them for the generated file. These are:

- an option that your file sets to an expression, below a condition or in more
  than one place
- an option that more than one of your files sets
- a list that other files add to
- an option that DrakeFlake manages or that has a staged change
- a value that you typed as a Nix expression, with a priority, for one host or for
  a specialisation

### Remove an entry

**Remove** stages the removal of every option that DrakeFlake sets in the entry,
also in specialisations. **Unstage** takes this back.

**Remove from My File…** removes an entry from your own files. The button is in the
row of the entry and in its form. For a user or a file system, a warning comes
first. If several of your files set the entry, all of them change. Read the diffs,
then click **Change … Files**. Comments inside the entry are removed with it.

After the write the app reads the entries again. If the entry is still there, a
message names the file that sets it, or says that a module does, and offers
**Undo**.

The button is disabled, with the file and the reason below it, if a part of the
entry comes from an `inherit`, is inside an expression or below a condition such as
`lib.mkIf`. The same applies if you may not write to one of the files, or if the
entry is in a module inside `flake.nix`. Delete the entry in the file yourself in
these cases.

When a user is removed, the next switch deletes the account on NixOS. The home
folder stays. nix-darwin deletes an account only if `users.knownUsers` has its
name.

> **Warning:** If you remove the user you are logged in as, you may not be able to
> log in again. Without `/`, `/boot` or `/nix`, the system may not boot. The app
> asks first in these cases. If it happened, start an older generation from the
> boot menu and add the entry again.

Keys that a module accepts but does not document do not appear in the form. Set
them in your own files, or set the whole option as a Nix expression.

## Where is this set?

Under **Current Value**, **Set in:** lists the files that define the option,
with a line number. The app finds the line from the file's syntax tree. Nested
attribute sets, `config = …` and `lib.mkIf`/`lib.mkMerge` wrappers are
included. Files that come from a flake input instead of your own flake are
marked "(flake input, read-only)".

To open a file, click its location. It opens in your default text editor.

- These editors open the file at the line: Zed, VS Code and VSCodium. On Linux
  also Kate, KWrite, GNOME Text Editor and Emacs. On a Mac also Sublime Text.
- On a Mac, the default editor is the app set for plain text files. To change
  it, select a `.txt` file in Finder and use Get Info → Open with → Change All….

## Change a setting in your own file

To change a value where you wrote it, use the button next to the file:

1. Under **Set in:**, click **Change in This File…**.
2. Enter the new value. The editor starts with the value from the file. It starts
   empty for a path, and for a list with an item of several lines.
3. Click **Show the Change…**. The value is checked against the option type.
4. Read the diff. Under the name of the file, **Used by:** lists the hosts of the
   flake that import it. They all get the new value.
5. Click **Change 1 File**.

> **Warning:** This writes to a file you wrote yourself. It does not rebuild the
> system, but the next rebuild uses the new value. To take the change back later,
> use git, for example `git restore configuration.nix`. That also drops other
> uncommitted changes in the file.

![The diff of a changed value, with the hosts that use the file](images/own-change.png)

Only the value is replaced. Comments and `lib.mkDefault`, `lib.mkForce` or
`lib.mkOverride` around it stay. A file that was edited after the diff was made
is left alone.

After the write the app evaluates the option again. If the value is not the one
you entered, for example because another file wins, or if it cannot be
evaluated, a message says so and offers **Undo**. **Undo** puts the old text
back, unless the file was edited in the meantime. Only the option is evaluated,
so a build can still fail.

The button is disabled, with the reason below it, in these cases:

- You may not write to the file or its folder.
- The file is a link to a place outside of the flake folder.
- The file sets the option in more than one place, or in a way the app cannot
  find, for example through a function.
- The file sets only parts of the option, or takes the value from an `inherit`.

If the value depends on a condition such as `lib.mkIf`, has comments inside it, or
is an expression, the file has **Edit the Expression…** instead. A list with
`pkgs.git` in it is an expression too. To add a package to it, see
[Add a package to your own file](packages.md#add-a-package-to-your-own-file).

A file from a flake input and a generated file have none of these buttons.

The change is not committed. See
[Your own files and commits](applying.md#your-own-files-and-commits).

## Edit an expression in your own file

If a value cannot be entered in the editor of its type, you can edit its text:

1. Under **Set in:**, click **Edit the Expression…**.
2. Edit the text. It is the whole value as the file has it, with `lib.mkIf`,
   comments and line breaks. The syntax is checked while you type.
3. Click **Show the Change…**, read the diff, then click **Change 1 File**.

> **Warning:** This writes to a file you wrote yourself. To take the change back
> later, use git, for example `git restore configuration.nix`. That also drops
> other uncommitted changes in the file.

![Editing an expression with lib.mkIf and a comment](images/own-expression.png)

The text is written as typed, without the spaces and empty lines around it. If it
ends in a `#` comment, the semicolon goes to the next line. The rest of the file
stays as it is. If the text uses `lib` or `pkgs`, the function at the top of the
file must take that argument. The app does not add it.

The type of the value is checked before the write if the value does not depend on
the file. Names from a `let` or from other function arguments, relative paths,
`lib.mkIf` and a place inside of a condition need the file around them. In this
case the review says that the value is checked after the write.

After the write the app evaluates the option. If that fails, a message offers
**Undo**. A value that evaluates counts as correct, also when another file wins,
so check **Current Value** afterwards.

## Remove a setting from your own file

1. Under **Set in:**, click **Remove from This File…**.
2. Read the note. It names the other places that set the option. If there are
   none, it says whether the option has a default.
3. Read the diff, then click **Change 1 File**.

> **Warning:** This deletes text from a file you wrote yourself. To take the
> removal back later, use git, for example `git restore configuration.nix`. That
> also drops other uncommitted changes in the file.

![The diff of a removed setting, with a note that nothing else sets it](images/own-removal.png)

The whole definition is removed, also one with a condition or an expression. A
comment inside the value or behind it on the same line goes with it, and so does
an attribute set that would be empty afterwards. A comment on the line above
stays.

If the option cannot be evaluated afterwards, for example because it has no
default and no other file sets it, a message says so and offers **Undo**.

The button is disabled, with the reason below it, in these cases:

- You may not write to the file or its folder.
- The file is a link to a place outside of the flake folder.
- The file sets the option in more than one place, only in parts, through an
  `inherit`, or in a way the app cannot find.
- The file is `flake.nix`.

As with a change, nothing is committed.

## Move a setting to your own files

A setting that DrakeFlake manages can move from the generated file to one of your
own files:

1. Click **Move to My Files…** on the page of the option, or in its row under
   **Managed by DrakeFlake** on the **Changes** page.
2. Click a file. The list has the files that the host imports. A file that cannot
   take the setting is disabled, with the reason below it.
3. Read the diffs, then click **Change 2 Files**.

> **Warning:** This writes to a file you wrote yourself. To take the move back
> later, use git. With automatic commits on, `git revert` with the commit of the
> move undoes it in both files.

![The diffs of a move, one for each file](images/move-to-own-file.png)

Either all files change, or none. If the value is not the same afterwards, a
message says so and offers **Undo**, and nothing is committed. See
[Your own files and commits](applying.md#your-own-files-and-commits).

- The setting is added to the attribute set of the module, next to a related one
  if there is one. A file that is not an attribute set or a function with
  `{ … }:` cannot take it.
- A setting with the priority **Override** gets the normal priority. Other
  priorities are kept.
- A setting limited to one host stays limited to it.
- A relative path in the value is adjusted to the folder of your file.

A move is refused in these cases:

- The setting has a staged change. Apply, save or unstage it first.
- Another file of yours already sets the option, and it takes a single value.
  Change the value there, and click **Remove from DrakeFlake File** instead.
- A specialisation sets the option too.
- The layout of the generated files was changed in the settings, but not saved
  yet.
- The value holds a relative path, and the generated entry file is outside of the
  flake folder.
- An inline module under `imports` of that file already sets the option.

`flake.nix` is not offered. For a nix-darwin host the list can miss files that
set no option.

## Write a value to your own file

A value that you typed can go into one of your own files without being staged:

1. In the **Change** section of the option, enter the value. Choose a priority or a
   host if you need one.
2. Click **Write to My File…**.
3. Click a file. A file that already sets the option comes first, and its value is
   replaced. In any other file the setting is added. A file that cannot take it is
   disabled, with the reason below it.
4. Read the diff, then click **Change 1 File**.

![Choosing the file for a value, with one file that cannot take it](images/own-place.png)

The value is checked against the option type first. After the write the option is
evaluated again, with **Undo** if the value is not the one you entered. The change
is not committed.

- If one of your files already sets the option and it takes a single value, the
  other files are disabled.
- With one of the **Add** priorities the items you typed are added to those that the
  file already sets. To take items out of a file, use **Change in This File…** there.
- An attribute set that the file already sets is refused with **Add**. Use
  **Change in This File…** for it.
- **Default**, **Force**, **Add first** and **Add last** are written as in a move. If
  you did not choose a priority, a `lib.mkForce` or `lib.mkDefault` in the file stays.
  Choose **Normal** to remove it.
- An expression in the file is replaced as well. A value with a condition such as
  `lib.mkIf`, or with comments inside it, is refused.
- For a module of Home Manager, only a file that already sets the option is offered,
  next to the files of the system. It cannot take a value that reads `config` or is
  limited to one host, because `config` holds the settings of the user there.

The button is disabled when DrakeFlake manages the option or a change for it is
staged. Use **Move to My Files…** for such a setting. In a specialisation the button
is hidden.

## Let DrakeFlake manage a setting

This is the reverse of a move. The setting leaves your own file and goes into the
generated file:

1. On the page of the option, click **Let DrakeFlake Manage It…**.
2. Read the diffs, then click **Change … Files**.

![The diffs of a setting that goes to the generated files](images/own-adopt.png)

Either all files change, or none. An automatic commit holds all of them. If the value
is not the same afterwards, a message offers **Undo**, and nothing is committed.
To take the setting back later, use **Move to My Files…**.

- A plain value can be edited as a **Value** afterwards. Anything else becomes a
  **Nix expression**.
- A setting without a priority gets the default one of the app, for example
  **Override** for a single value. `lib.mkDefault`, `lib.mkForce`, `lib.mkBefore` and
  `lib.mkAfter` are kept.
- A relative path is adjusted to the folder of the generated entry file.
- A comment on the line of the setting is removed with it. The review says so.
- If other hosts import only one of the two files, the review names those that lose or
  get the setting. Not every host or Home Manager user tells what it imports. In this
  case the review says that others can lose the setting.

The button is disabled, or the review shows the reason, in these cases:

- More than one place or file of yours sets the option.
- The value depends on a condition, has comments inside it, comes from an `inherit` or
  is set through a function.
- The value needs a name that only your file has, for example `inputs` or a variable
  from a `let`. The names `config`, `lib` and `pkgs` work. In a module of Home Manager,
  `config` does not.
- The priority is written with another function or number, for example
  `lib.mkOverride 80`, or does not apply to the type of the option.
- A specialisation sets the option in DrakeFlake.
- The host does not import the generated file yet.

## See everything your host sets

The **Configured** view lists every option your host's own configuration files
define, with its current value and the file it is set in. A count line says how
many options your configuration sets on this host.

- Type into **Search configured options** to narrow the list.
- Click an option to open its details.
- Tags show **managed** for options the generated file sets, **staged** for
  options with a pending change and **read-only** for options you cannot set.
- **Refresh** re-evaluates options and values.

The first run can take several minutes and shows
**Evaluating your configuration…** until it is done. Afterwards the result is
cached.
If it shows **Could not evaluate your configuration**, see
[Troubleshooting](troubleshooting.md).

![The Configured view of the Options page](images/configured.png)

## Related

- [Reviewing and applying](applying.md)
- [Home Manager](home-manager.md)
- [Nix functions](functions.md)
- [Troubleshooting](troubleshooting.md)
