# Write a recipe

A recipe is one file, `crates/recipes/data/<id>.toml`. The build collects the
folder, so nothing else lists it.

1. Write the file. The `id` is the name of the file.
2. Run `scripts/recipe-texts.sh`. It writes `docs/src/recipe-list.md` and one
   script with the texts for the translators. After a merge, run it again instead
   of solving conflicts by hand. Leave `i18n/*.ts` alone.
3. Run `scripts/recipe-check.sh <id>`. It evaluates a whole configuration for
   every answer (see [The check](#the-check)).
4. Run `cargo nextest run -p drakeflake-recipes -p drakeflake-app`. The tests
   cover every recipe, so a new one needs a test only for something new.
5. A new way to answer, to refuse or to warn needs a self-test step. A plain
   recipe goes into the list in `looks()` of `src/qml/selftest/recipesmore.js`.

## The file

```toml
id = "backup"
category = "backup"
title = "Back up my files"
summary = "Copies your folders to another place every day."
keywords = "backup restic restore copy"
kinds = ["nixos"]
```

| Key        | Meaning                                                                                                                                                                                            |
| ---------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `category` | `apps`, `audio`, `backup`, `desktop`, `development`, `devices`, `gaming`, `graphics`, `language`, `laptop`, `networking`, `printing`, `security`, `server`, `system`, `terminal`, `virtualisation` |
| `title`    | What the user wants, as a sentence without a full stop. Name the subject, since the search does not count words such as "computer"                                                                 |
| `keywords` | Single English words. The first one has to find the recipe in the search by intent                                                                                                                 |
| `kinds`    | `nixos`, `darwin` and `home` (Home Manager without a system)                                                                                                                                       |
| `effect`   | `login` or `reboot`. Joining a group makes it `login` by itself                                                                                                                                    |
| `needs`    | Hardware without which the recipe is off. See `crates/recipes/src/recipe/need.rs`. A new need also gets a text in `words.js`                                                                       |

The parts below are lists of tables. Each takes `when = { question = "answer" }`,
also with several answers in a list. All of them have to fit. `kind` can be used
like a question, with `nixos`, `darwin` and `home`.

### `[[question]]`

| `kind`   | Answer                                                                                                          |
| -------- | --------------------------------------------------------------------------------------------------------------- |
| `choice` | The `value` of one `[[question.choice]]`                                                                        |
| `switch` | `yes` or `no`                                                                                                   |
| `who`    | `system` or `home`. Only asked with Home Manager. Everything with `home = true` depends on it                   |
| `text`   | One line. `check` is `path`, `ssh-key`, `domain`, `email`, `word` or `time`                                     |
| `number` | A whole number between `min` and `max`                                                                          |
| `list`   | One item per line. `check` counts for each of them                                                              |
| `secret` | The path of a file outside of the flake, or a secret of sops-nix from the list. Never ask for the secret itself |

- `default` is the answer until the user gives one. Take the safe one.
- `rare = true` moves the question below **More**.
- `needs` turns "yes" or a choice off without some hardware. `suggest = true` on a
  switch, or `suggest = "<need>"` on a choice, makes it the default with it. `on`
  on a choice makes it the default while an option is on.
- Typed questions need an `example`. The page shows it, and the check uses it.
- `optional = true` allows an empty text. Settings that use it are left out then.

### `[[set]]`

| Key       | Meaning                                                                                                                     |
| --------- | --------------------------------------------------------------------------------------------------------------------------- |
| `options` | Names of one option, the newest first. The first one that the configuration knows is used                                   |
| `input`   | The value as the user would type it in the app. Lists take one item per line, or packages, numbers and switches with spaces |
| `nix`     | An expression instead of `input`, for sets and for lists of paths. Two recipes cannot add expressions to the same list      |
| `type`    | The type of a key in a set of any keys. Only for the editor of the app                                                      |
| `home`    | An option of Home Manager                                                                                                   |
| `on`      | Set it only while this option is on, for example for one boot loader                                                        |
| `from`    | The `id` of the `[[input]]` that brings the option                                                                          |

If the app does not understand the type of an option, it writes `input` as Nix.
`true`, `false`, `null` and whole numbers stay as they are, everything else
becomes a string.

Settings of one list are joined, within a recipe and between recipes. A list given
as `nix` and a single value belong to one recipe. A list that still has its default
is replaced, as NixOS does it.

### The other parts

- `[[package]]` has `attr`, and `home = true` for the packages of a home.
- `[[group]]` has the `name` of a group that the user joins. `root = true` warns
  that its members can become root.
- `[[unfree]]` has the `attr` of an unfree package, also of one below
  `[[package]]`. The page asks for permission. Never set `allowUnfree`.
- `[[exclude]]` has an `option` that must not be on. If the two always rule each
  other out, add them to a group in `conflicts.toml`.
- `[[refuse]]` has a `text` and holds the recipe back while `when` fits, unless
  one of the options in `unless` has a value. Use it for answers that lock the
  user out or lose data.
- `[[input]]` has `id`, `flake` and `module`, the name below `nixosModules`,
  `darwinModules` or `homeModules`. The page sends the user to **Add Input** while
  the options of `from` are missing.
- `[[note]]` has a `text`.
- `[[step]]` has an `id`, a `text`, and a `command` for the terminal or a `line`
  for a Nix file. `before = true` puts it before applying. With `must = true`
  nothing can be staged until it is ticked. The app runs none of the commands.

### Placeholders

They work in `options`, `input`, `nix`, `command`, `line` and `default`, and are
quoted for their place. Do not put quotes around them.

| Placeholder                                | Value                                                |
| ------------------------------------------ | ---------------------------------------------------- |
| `{answer.<id>}`                            | The answer to a question                             |
| `{user}`, `{home}`                         | The user and the home folder. The page asks for whom |
| `{flake}`                                  | The folder of the flake                              |
| `{battery}`                                | One setting for each battery                         |
| `{bus.intel}`, `{bus.amd}`, `{bus.nvidia}` | The address of a graphics chip, as PRIME wants it    |

A part whose placeholder has no value is left out. Other braces are text.

## Rules

- Look every option up in the nixpkgs of the test flake, not in a wiki.
- Accept no licence for the user. Use a step with `must = true`.
- What cannot be undone by going back a generation is a step or a note, not a
  setting. This is true for partitions, firmware, databases and secure boot.
- Say when a setting opens the firewall, gives root rights or sends data away.
- Everything outside of the configuration is a step, with its command.
- Texts are plain: no Markdown, quotes, semicolons or placeholders. Titles of
  questions are sentences in the words of the user, not names of options.
- A choice says what the user gets. The name of the program belongs into `hint`.
- An option of another recipe is fine. **Remove** leaves what another recipe uses.

## The check

`scripts/recipe-check.sh [id…]` runs the ignored test in
`crates/recipes/src/tests/live.rs`. It takes the options of `hmflake`,
`darwinflake` and `homeflake`, two made up computers, and the answers that the
page suggests. Then it changes one answer after the other, and at last gives the
last answer to all questions. Each case is evaluated up to the derivation of the
system, so a missing option, a wrong type, a failed assertion and an unfree
package that is not listed fail. Nothing is built.

It needs the network for the first run and for recipes with an `[[input]]`. A
system takes about ten seconds and two gigabytes of memory, four at a time.

It does not see whether a service starts or a device works. Say so in your
report.
