pragma ComponentBehavior: Bound

import QtQuick
import QtTest

import "../src/qml/pages/cleanup"
import "../src/qml/pages/cleanup/keepers.js" as Keepers

TestCase {
    id: test

    function keeper(kind: string, path: string, freed: real, extra: var): var {
        return Object.assign({
            id: kind + ":" + path,
            kind: kind,
            path: path,
            name: "hello",
            count: 1,
            freed: freed,
            kept: false,
            removable: kind === "shell" || kind === "result"
        }, extra);
    }

    function rowAt(section: var, index: int): var {
        const rows = [];

        function collect(item: var): void {
            if (item.objectName === "keeperRow")
                rows.push(item);
            for (const child of item.children)
                collect(child);
        }
        collect(section);
        return rows[index];
    }

    function make(rows: var): var {
        model.keepers = {
            rows: rows,
            nh: true,
            error: ""
        };
        model.changes = [];
        const section = createTemporaryObject(sectionComponent, test);
        waitForRendering(section);
        return section;
    }

    function test_long_list_shows_the_largest_until_asked_for_all() {
        const rows = [];
        for (let at = 0; at < 12; at += 1)
            rows.push(test.keeper("other", "/work/link-" + at, 100 - at));
        const section = test.make(rows);

        verify(test.rowAt(section, 7));
        compare(test.rowAt(section, 8), undefined);

        const all = findChild(section, "keepersAll");
        compare(all.text, "Show All (12)");
        mouseClick(all);
        tryVerify(() => test.rowAt(section, 11) !== undefined);
    }

    function test_keeping_and_letting_go_need_no_question() {
        const section = test.make([test.keeper("shell", "/work/site", 5), test.keeper("result", "/work/result", 3, {
                kept: true
            })]);

        mouseClick(findChild(test.rowAt(section, 0), "keeperKeep"));
        mouseClick(findChild(test.rowAt(section, 1), "keeperKeep"));
        compare(model.changes, ["shell:/work/site keep", "result:/work/result release"]);
    }

    function test_removing_asks_first() {
        const section = test.make([test.keeper("shell", "/work/site", 5)]);

        mouseClick(findChild(test.rowAt(section, 0), "keeperRemove"));
        tryVerify(() => section.removeDialog.opened);
        compare(model.changes, []);
        compare(section.removeDialog.title, "Remove site?");

        section.removeDialog.customFooterActions[0].trigger();
        compare(model.changes, ["shell:/work/site remove"]);
    }

    function test_only_shells_and_results_can_be_removed() {
        const section = test.make([test.keeper("profile", "/nix/var/nix/profiles/system", 9), test.keeper("running", "", 0)]);

        for (const at of [0, 1]) {
            verify(!findChild(test.rowAt(section, at), "keeperRemove").visible);
            verify(!findChild(test.rowAt(section, at), "keeperKeep").visible);
        }
        compare(findChild(test.rowAt(section, 0), "keeperTitle").text, "System Generations");
        compare(findChild(test.rowAt(section, 1), "keeperSize").text, "shared");
    }

    function test_markup_in_a_folder_name_is_shown_as_text() {
        const section = test.make([test.keeper("shell", "/work/<b>site", 5)]);

        const title = findChild(test.rowAt(section, 0), "keeperTitle");
        compare(title.text, "<b>site");
        compare(title.textFormat, Text.PlainText);
    }

    function test_summary_counts_each_kind() {
        const parts = [test.part("profile", 2), test.part("profile", 1), test.part("shell", 5), test.part("result", 1)];

        compare(Keepers.summary({
            parts: parts
        }, "3 GiB"), "Removes 3 generations, 1 dev shell, 1 build result and frees up to 3 GiB.");
        compare(Keepers.summary({
            parts: []
        }, "1 GiB"), "Nothing is old enough to go. Unused store paths free up to 1 GiB.");
    }

    function part(kind: string, count: int): var {
        return {
            kind: kind,
            count: count,
            path: "/x",
            generations: []
        };
    }

    function test_the_dialog_starts_a_cleanup_only_on_its_button() {
        const sheet = createTemporaryObject(sheetComponent, test, {
            preview: {
                parts: [Object.assign(test.part("profile", 2), {
                        path: "/nix/var/nix/profiles/system",
                        generations: [4, 5]
                    })],
                freed: 1024
            }
        });
        spy.target = sheet;
        spy.clear();
        sheet.open();
        tryVerify(() => sheet.opened);

        compare(findChild(sheet.contentItem, "cleanupPreviewLine").text, "System Generations: 4, 5");
        keyClick(Qt.Key_Return);
        compare(spy.count, 0);

        sheet.customFooterActions[0].trigger();
        compare(spy.count, 1);
    }

    name: "CleanupKeepers"
    when: windowShown
    visible: true
    width: 700
    height: 900

    FakeModel {
        id: model

        property var keepers: ({})
        property bool keepers_loading: false
        property var changes: []

        function change_keeper(id: string, action: string): void {
            model.changes = model.changes.concat([id + " " + action]);
        }

        of: "GenerationsModel"
        helpers: ["changes"]
    }

    SignalSpy {
        id: spy

        signalName: "confirmed"
    }

    Component {
        id: sectionComponent

        KeepersSection {
            width: test.width
            generationsModel: model
        }
    }

    Component {
        id: sheetComponent

        PreviewSheet {
            keep: 5
            nh: false
        }
    }
}
