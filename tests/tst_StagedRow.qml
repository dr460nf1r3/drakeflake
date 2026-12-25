import QtQuick
import QtTest

import "../src/qml/pages/changes"

Item {
    id: root

    width: 600
    height: 300

    Component {
        id: rowComponent

        StagedRow {
            width: root.width
            key: "option:services.openssh.enable"
            kind: "option"
            name: "services.openssh.enable"
            change_type: "set"
            before: ""
            after: "true"
            check: ""
            check_message: ""
            priority: ""
            mode: ""
            host: ""
            note: ""
            specialisation: ""
            user: ""
        }
    }

    SignalSpy {
        id: openedSpy

        signalName: "optionOpened"
    }

    TestCase {
        function test_enterOpensTheOption(): void {
            const row = createTemporaryObject(rowComponent, root);
            openedSpy.target = row;
            openedSpy.clear();
            root.forceActiveFocus();
            keyClick(Qt.Key_Tab);
            verify(row.visualFocus);
            keyClick(Qt.Key_Return);
            compare(openedSpy.count, 1);
        }

        function test_aPackageNamesItsSource_data(): var {
            return [
                {
                    tag: "taken",
                    kind: "package",
                    change_type: "take",
                    before: "",
                    after: "nixpkgs #7",
                    text: "Take package from nixpkgs #7: fixes a crash"
                },
                {
                    tag: "back to normal",
                    kind: "package",
                    change_type: "add",
                    before: "nixpkgs #7",
                    after: "",
                    text: "Normal package instead of the one from nixpkgs #7"
                },
                {
                    tag: "source",
                    kind: "source",
                    change_type: "update",
                    before: "1111111",
                    after: "2222222",
                    text: "Update from 1111111 to 2222222"
                },
                {
                    tag: "customised",
                    kind: "customised",
                    change_type: "set",
                    before: "",
                    after: "overlay",
                    text: "Customise everywhere: fixes a crash"
                },
                {
                    tag: "no longer customised",
                    kind: "customised",
                    change_type: "remove",
                    before: "",
                    after: "",
                    text: "The package of nixpkgs again"
                },
                {
                    tag: "module",
                    kind: "module",
                    change_type: "remove",
                    before: "",
                    after: "",
                    text: "Remove the import from nixos-hardware"
                },
                {
                    tag: "form of the unfree names",
                    kind: "unfree-list",
                    change_type: "add",
                    before: "",
                    after: "",
                    text: "Write it the way the nixpkgs of your flake reads it"
                },
                {
                    tag: "unfree",
                    kind: "unfree",
                    change_type: "add",
                    before: "",
                    after: "",
                    text: "Let nixpkgs build it"
                },
                {
                    tag: "no longer insecure",
                    kind: "insecure",
                    change_type: "remove",
                    before: "",
                    after: "",
                    text: "Do not let nixpkgs build it any more"
                },
                {
                    tag: "module of an input",
                    kind: "flake-module",
                    change_type: "add",
                    before: "",
                    after: "",
                    text: "Import from the input"
                }
            ];
        }

        function test_aPackageNamesItsSource(data: var): void {
            const row = createTemporaryObject(rowComponent, root, {
                kind: data.kind,
                change_type: data.change_type,
                before: data.before,
                after: data.after,
                note: "fixes a crash"
            });
            compare(findChild(row, "stagedChangeValue").text, data.text);
        }

        function test_itNamesTheSpecialisation(): void {
            const row = createTemporaryObject(rowComponent, root);
            compare(row.settings, "");
            row.specialisation = "gaming";
            verify(row.settings.includes("gaming"), row.settings);
            row.user = "alice";
            compare(row.settings, qsTr("for user %1").arg("alice") + " · " + qsTr("in specialisation %1").arg("gaming"));
        }

        function test_aMarkerInAValueStays(): void {
            const row = createTemporaryObject(rowComponent, root, {
                before: "\"%1 min\"",
                after: "\"%1 h\""
            });
            compare(findChild(row, "stagedChangeValue").text, "\"%1 min\"  →  \"%1 h\"");
        }

        name: "StagedRow"
        when: windowShown
    }
}
