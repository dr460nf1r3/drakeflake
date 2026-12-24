import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/pages"

Item {
    id: root

    function applicationWindow(): var {
        return {
            overlay: root.Controls.Overlay.overlay
        };
    }

    width: 1000
    height: 900

    FakeSpecialisations {
        id: fakeChanges
    }

    QtObject {
        id: fakeOptions

        property int revision: 0

        function details(name: string): var {
            return name.startsWith("a.") ? {
                name: name,
                type: name === "a.names" ? "list of string" : "boolean",
                kind: name === "a.names" ? "raw" : "bool",
                choices: [],
                userFiles: [],
                valueState: "ready",
                valueInput: "false"
            } : {};
        }

        function request_value(name: string): void {
        }
    }

    QtObject {
        id: fakeApp

        readonly property var optionModel: fakeOptions
        readonly property var changeModel: fakeChanges
        readonly property var systemModel: QtObject {
            property var capabilities: ({
                    specialisations: true
                })
        }
        readonly property var pageStack: null
        readonly property bool vibrancy: false
        readonly property string highlightTheme: ""
        property var unstagedDrafts: ({})

        function docText(text: string): string {
            return text;
        }
    }

    Component {
        id: pageComponent

        OptionDetailsPage {
            app: fakeApp
            anchors.fill: parent
        }
    }

    TestCase {
        function init(): void {
            fakeApp.unstagedDrafts = {};
            fakeChanges.calls = [];
        }

        function opened(): var {
            const page = createTemporaryObject(pageComponent, root);
            page.show("a.enable", "");
            return page;
        }

        function test_aScopeShowsItsOwnValue(): void {
            const page = opened();
            compare(page.editText, "false");
            verify(findChild(page, "scopeElsewhere").visible);

            page.chooseScope("gaming", "");
            compare(page.editText, "true");
            verify(!page.dirty);
            verify(!findChild(page, "priorityBox").visible);

            page.chooseScope("", "");
            compare(page.editText, "false");
            verify(!page.dirty);
        }

        function test_typedTextMovesToTheScopeAndIsStagedThere(): void {
            const page = opened();
            page.editSettings("typed", "force");
            page.edit("maybe");
            page.chooseScope("travel", "");
            compare(page.editText, "maybe");
            compare(fakeApp.unstagedDrafts["a.enable"].specialisation, "travel");

            page.stage();
            compare(fakeChanges.calls, [["a.enable", "maybe", "travel", ""]]);
        }

        function test_aListKeepsItsPriority(): void {
            const page = opened();
            page.show("a.names", "gaming");
            verify(findChild(page, "priorityBox").visible);
        }

        function test_theSameOptionOpensInAnotherScope(): void {
            const page = opened();
            page.show("a.enable", "gaming");
            compare(page.editText, "true");
        }

        name: "OptionScope"
        when: windowShown
    }
}
