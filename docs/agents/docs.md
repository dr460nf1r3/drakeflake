# User documentation

## Layout and build

- `docs/src/SUMMARY.md` is the table of contents. A new page needs an entry, and
  its title must match.
- The site is Starlight in `docs/site`. `docs/site/guide.mjs` writes its pages
  from `docs/src` and the sidebar from `SUMMARY.md`. Never edit
  `docs/site/src/content`, which is generated and ignored by git.
- `guide.mjs` turns the first `# Title` line into the page title, `> **Note:**`
  and `> **Warning:**` quotes into asides, and `page.md#anchor` links into site
  addresses. `introduction.md` is the start page.
- `scripts/build-docs.sh` builds into `docs/site/dist`. `pnpm dev` in `docs/site`
  shows the site and follows edits of the pages in `docs/src`. Restart it after a
  change to `SUMMARY.md` or an image. `docs.yml` publishes every push to `main`
  and builds every pull request.
- Screenshots: `SELFTEST_DESKTOP_THEME=1 scripts/selftest.sh <suite>`, then copy
  from the run's `shots/`. Retina shots are 3200 x 1800. Scale to 1600 x 900
  with `sips -z 900 1600`.
- The sidebar needs a window height of 1120. `09m-installed` shows the name of the
  real host, and `09e-inputs-preview` compares no versions for a test host. Take
  both from a changed QML copy (`DRAKEFLAKE_QML_DIR`).
- With `SELFTEST_DESKTOP_THEME`, shots of the Overview leave out the system label
  of the real machine. The number of its generation stays.
- `08g-details-why` and `rescue-page` show packages and generations of the real
  machine. Do not use them in the guide.
- `darwin-settings.png` and `darwin-option-details.png` need a Mac.
- `docs/src/glossary.md` is generated. The texts live in
  `src/qml/main/glossary.js`. Run `scripts/glossary-docs.sh` after a change
  there or after a heading was renamed that a term links to. A test of
  `drakeflake-lint` compares the page, so the flake check `lint` fails when it is
  out of date.
- `docs/src/recipe-list.md` and the scripts for `lupdate` are generated from the
  recipes in `crates/recipes/data/*.toml`. Run `scripts/recipe-texts.sh` after a
  change there, then `i18n/update.sh`. A test of `drakeflake-recipes` fails while
  they are out of date.
- The app shows these pages in **Documentation**. The package copies `docs/src`
  at build time (`DRAKEFLAKE_DOCS_DIR`).
- The app renders Markdown text and tables, fenced code, `images/` paths, `<img>`
  lines and `> **Warning:**` or `> **Note:**` quotes. Use nothing else.
- A section's **Help** button opens the heading in its `help` field in
  `src/qml/main/sections.js`. Rename such a heading together with that field.

## Rules

- No semicolons in prose, list items, table cells or alt text.
- Every bold UI label matches a `qsTr` string exactly.
- Every behaviour claim is backed by the code.
- Keep anchors that other pages link to. Grep for `page.md#anchor` first.
- Wrap prose at 80 columns.
- It is a desktop app. Never write "refresh the page" or "contact support".

## Page shapes

- A page covers every control of its area, matches the code today, and is
  written for a task.
- Anything that needs root, changes the system or deletes data gets a warning
  that says how to undo it.
- Use real option names, values and search terms. Use one word per thing.
- End each page with `## Related`, and two to four next pages.
- Voice: plain and second person. "Click **Apply**", not "Execute the apply
  operation".

## Troubleshooting and FAQ

Troubleshooting entries use `## <Problem in the user's words>`, then **Symptoms**,
**Cause**, **Solution** and, only when real, **Prevention**. FAQ entries use
`## Question?` with the answer first.
