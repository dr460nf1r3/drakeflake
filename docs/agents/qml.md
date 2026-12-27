# QML, models and icons

- Qt 6.11 conventions: `pragma ComponentBehavior: Bound`, qualified ids
  (`page.x`), typed properties and functions, interaction signals
  (`textEdited`, `activated`) for write-back.
- Every fixed choice is a `FilterPicker`, never a `ComboBox`. Free text with
  suggestions is a `TextField` with a `FilterPicker` next to it.
- No page takes the keyboard focus by itself, except a column that is only a search
  (`PackageHistoryPage.qml`). A page with a `typeIn(text)` gets
  what is typed while nothing else wants it (`main/TypeAhead.qml`). A `ListView` with selectable rows
  holds a `ClearSelection`, or Qt frames the first row of every new model.
- No `Kirigami.FormLayout`: it centres itself and scrolls to focus. Use a
  left-aligned `GridLayout` with `FieldLabel`.
- The QML engine lacks some functions of newer JavaScript, such as
  `Object.fromEntries`. qmllint accepts them, and they fail when the line runs.
  `drakeflake-lint` knows the list (`no-missing-function`).
- `no-bare-component` rejects a control that the app wraps. Add new wrappers to
  its table.
- Never override FINAL properties (`state`, `baseline`, `action`). The component
  then fails to load.
- Free text (values, branch names, paths, links) goes into a translated text with
  `Helpers.fill`. Chained `.arg()` calls also fill a `%1` inside of such a text.
- Models never borrow each other. Cross-model work goes through `hub::Mailbox`.
- What a model holds about one flake or host is dropped on its `Reset` message.
  `Mailboxes::announce_load` posts it, and does not compile until a new mailbox
  is named there. A model keeps no copy of the target to compare with.
- A new model gets one line in `mailboxes!` (`hub/mailboxes.rs`), one in `models!`
  (`wiring.rs`) and one property in `Main.qml`. The compiler then asks for its
  reset and its constructor, and a test compares the names with `Main.qml`.
- A word is explained with `term: "priority"` on a `FieldLabel`, `SectionHeading`
  or `Tag`, or with `term` in `main/sections.js` for the title of a page. The
  texts are in `main/glossary.js`. Mark a word once per page, and never in the
  rows of a list, since each mark is one more stop for Tab.
- On a translucent window a page has no background. A card is a `Card`, and the
  rows of a list have a `SelectionBackground`, since the background of the style
  is solid.
- A page whose toolbar cancels the running operation says so with
  `cancelsOperation`. The status bar then leaves its own Cancel out.
- An option that was found elsewhere opens through `app.revealOption`, which also
  marks its row in the list.
- A new section gets one entry in `main/sections.js`, one component of the same
  name in `main/PageComponents.qml`, one item in `main/ViewMenu.qml` and one variant of
  `Section` in `crates/open`. `main/Navigation.qml` opens it, and `Main.qml` stays as it is.
- A model calls the functions of the hub modules, `pins::check(&self.hub)`. `Hub`
  itself answers only for the state it hides. A function that only the hub may
  call is `pub(super)`.
- A model asks through `Hub::ask_about_target`, or `Hub::ask` for a read that
  goes on when another target loads. It keeps the ticket in a `Request`, which
  holds running, cancel and error, and drops late answers. Every question ends
  with a `Reply`, also after a panic, a reload or without a target.
- `Request::cancel` waits for the job to end and shows no error.
  `Request::reset` forgets it at once.
- A page says what it loads with one `PageLoad`. Bind `targetReady` when it needs
  a target, `running` when a run can change it, `basis` for anything else it
  depends on, and `loaded` when what is there may stay. Never react to
  `target_ready` or `visible` by hand.
- Structured data is `serde_json::Value`. QML never parses or stringifies model
  data. QML numbers are floats, so pass integers that must stay integers as `i32`.
- What was typed and is not staged lives in `app.drafts` (`main/Drafts.qml`) and
  nowhere else. A page shows `drafts.of(…) ?? drafts.saved(…)` and forwards each
  input to `drafts.edit`. It keeps no copy of the text. A test uses the real
  `Drafts` with a stand-in for the change model.
- What a field starts with depends on the priority, and `field_start` of the
  change model answers it. With an adding priority it leaves out the items that
  other files set, since they would be written twice. `Drafts.prioritised` keeps
  typed items through a change of the priority.
- Drafts stay in QML. A slot returns a new object on every call, so a key press
  would reach all fields of a form. `tst_DraftTyping.qml` counts that.
- A binding that calls a model slot depends on the model's `revision` through
  `void model.revision;`. A bare `model.revision;` keeps the dependency too, but
  qmllint reports it as `confusing-expression-statement`.
- The tour finds a control through `tourAnchors` of its page, by the keys of
  `anchor` in `main/tour.js`. An anchor is an item or an action of the toolbar.
  `tst_TourAnchors.qml` fails when a page loses one.
- Bump `API_VERSION` (`models/system.rs`) and `expectedApi` (`Main.qml`) when QML
  uses new slots or properties. An older binary then shows the rebuild banner.
- A text for a key from Rust stays in QML, as one `case` of a script. A Rust test
  compares the keys with `script_cases` (`hub/test_support.rs`).
- A change of files is shown on `pages/review/ReviewPage.qml`. The page of a
  feature fills its properties and handles `confirmed` and `closed`.
- Icons are freedesktop action names that exist in Breeze. No `-symbolic`, and
  no names shared with app, place, mimetype or emblem icons (those render in
  colour). `text-x-log` is the one exception, since `viewlog` draws as a speech
  bubble. Own icons come from `scripts/make-icons.py`.
- File choosers use `PortalPicker` (xdg-desktop-portal via zbus).

## Fakes in the QML tests

- `tests/recorded/<Model>.json` holds the properties, slots and signals of each
  model, and one example of each JSON form. The app tests write it, and fail
  while it is out of date. After a change to a model run
  `scripts/record-models.sh`, then `scripts/qmltest.sh`, which names the fakes to
  change.
- A new model, JSON member or JSON form gets its example in
  `models/<model>/tests/recorded.rs`. An `Option` needs one example with and one
  without a value. A map with free keys needs a key that is no identifier, such
  as `users.users.alice`.
- A fake is a `FakeModel` with `of: "<Model>"`. A member that only the tests use
  goes into `helpers`. A slot returns its JSON through `like`, which checks it and
  adds an empty value for each key left out. A fake with rows is a `ListModel`
  that holds a `FakeModel` in `recorded`.
- `FakeApp` stands for the window. A test sets only the models that it needs, and
  reads requests such as `showOption` from `shown` or `shownOf`.
- Fakes belong to the file and get reset in `init`. One made inside a test hangs
  the run, since it holds a `TestCase` of its own.
