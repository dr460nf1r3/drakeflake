import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/pages/entries"

Item {
    id: root

    readonly property int fieldCount: 60

    function applicationWindow(): var {
        return {
            overlay: root.Controls.Overlay.overlay
        };
    }

    width: 900
    height: 1200

    FakeEntries {
        id: fake
    }

    // Counts what a key press asks the models for.
    FakeModel {
        id: counting

        readonly property int revision: fake.changeModel.revision
        property var asked: ({})

        function note(name: string): void {
            counting.asked[name] = (counting.asked[name] ?? 0) + 1;
        }

        function entries(parentName: string): var {
            counting.note("entries");
            return fake.changeModel.entries(parentName);
        }

        function entry_options(entry: string, specialisation: string): var {
            counting.note("entry_options");
            return fake.changeModel.entry_options(entry, specialisation);
        }

        function host_scope_allowed(name: string): bool {
            counting.note("host_scope_allowed");
            return false;
        }

        function setting(name: string, specialisation: string): var {
            counting.note("setting");
            return fake.changeModel.setting(name, specialisation);
        }

        function field_start(name: string, specialisation: string, about: var): var {
            counting.note("field_start");
            return fake.changeModel.field_start(name, specialisation, about);
        }

        function validate(type: string, input: string, mode: string): string {
            counting.note("validate");
            return "";
        }

        function specialisations(): var {
            return [];
        }

        of: "ChangeModel"
        helpers: ["asked", "note"]
    }

    FakeApp {
        id: typingApp

        optionModel: fake.optionModel
        changeModel: counting
        ownFilesModel: fake.ownFilesModel
        systemModel: fake.systemModel
    }

    Component {
        id: pageComponent

        EntryPage {
            app: typingApp
            options: fake.optionModel
            parentName: "users.users"
            entry: "users.users.alice"
            anchors.fill: parent
        }
    }

    TestCase {
        function test_aKeyPressAsksLittle_data(): var {
            return [
                {
                    tag: "empty",
                    typed: 0
                },
                {
                    tag: "typed",
                    typed: 40
                }
            ];
        }

        function test_aKeyPressAsksLittle(data: var): void {
            typingApp.drafts.byTarget = {};
            fake.optionModel.fields = Array.from({
                length: root.fieldCount
            }, (_, index) => ({
                        path: "field" + index,
                        group: "usual",
                        kind: "string"
                    }));
            const page = createTemporaryObject(pageComponent, root);
            waitForRendering(page);
            for (let index = 1; index <= data.typed; index++)
                page.edit("users.users.alice.field" + index, {
                    text: "x"
                });

            const list = findChild(page, "fieldList");
            const field = list.itemAtIndex(0);
            const input = findChild(field, "valueField");
            input.forceActiveFocus();
            keyClick("a");
            keyClick("d");
            keyClick(Qt.Key_Left);
            wait(50);
            counting.asked = {};

            const started = Date.now();
            for (let index = 0; index < 100; index++)
                keyClick("b");
            const spent = Date.now() - started;

            console.info(data.tag + ": " + spent / 100 + " ms per key, asked " + JSON.stringify(counting.asked));
            verify(counting.asked.validate < 2 * 100, "every field is checked again");
            verify((counting.asked.setting ?? 0) < 2 * 100, "every field is read again");
            verify((counting.asked.field_start ?? 0) < 4 * 100, "every field looks for its start again");
            compare(input.text, "a" + "b".repeat(100) + "d");
            compare(input.cursorPosition, 101);
            verify(input.activeFocus);
            compare(list.itemAtIndex(0), field);
        }

        name: "DraftTyping"
        when: windowShown
    }
}
