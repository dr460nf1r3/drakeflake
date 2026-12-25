# QML, models and icons

- Qt 6.11 conventions: `pragma ComponentBehavior: Bound`, qualified ids
  (`page.x`), typed properties and functions, interaction signals
  (`textEdited`, `activated`) for write-back.
- Every fixed choice is a `FilterPicker`, never a `ComboBox`. Free text with
  suggestions is a `TextField` with a `FilterPicker` next to it.
- No page takes the keyboard focus by itself. A `ListView` with selectable rows
  holds a `ClearSelection`, or Qt frames the first row of every new model.
- No `Kirigami.FormLayout`: it centres itself and scrolls to focus. Use a
  left-aligned `GridLayout` with `FieldLabel`.
- Never override FINAL properties (`state`, `baseline`, `action`). The component
  then fails to load.
- Free text (values, branch names, paths, links) goes into a translated text with
  `Helpers.fill`. Chained `.arg()` calls also fill a `%1` inside of such a text.
- Models never borrow each other. Cross-model work goes through `hub::Mailbox`.
- What a model holds about one flake or host is dropped on its `Reset` message,
  which `hub/load.rs` posts when another target loads. A background answer about
  the target goes through `Hub::post_about_target`, so it cannot arrive late. The
  page loads again when `target_ready` becomes true.
- Structured data is `serde_json::Value`. QML never parses or stringifies model
  data. QML numbers are floats, so pass integers that must stay integers as `i32`.
- A binding that calls a model slot depends on the model's `revision` through
  `void model.revision;`. A bare `model.revision;` keeps the dependency too, but
  qmllint reports it as `confusing-expression-statement`.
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
