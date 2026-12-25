import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/main/helpers.js" as Helpers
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

        function entry_parent(name: string): string {
            return "";
        }

        function request_value(name: string): void {
        }
    }

    QtObject {
        id: fakeApp

        readonly property var optionModel: fakeOptions
        readonly property QtObject secretsModel: QtObject {
            readonly property var host: ({
                    known: true
                })
            readonly property bool reading: false

            function takes(name: string): bool {
                return name === "a.names";
            }
        }
        readonly property var changeModel: fakeChanges
        readonly property var systemModel: QtObject {
            property var capabilities: ({
                    specialisations: true
                })
        }
        readonly property var pageStack: null
        readonly property bool vibrancy: false
        readonly property string highlightTheme: ""
        property var targetDrafts: ({})
        property string draftTarget: "/flake#alpha"
        readonly property var unstagedDrafts: fakeApp.targetDrafts[fakeApp.draftTarget] ?? {}

        function storeDraft(key: string, draft: var): void {
            fakeApp.targetDrafts = Helpers.withDraft(fakeApp.targetDrafts, fakeApp.draftTarget, key, draft);
        }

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
            fakeApp.targetDrafts = {};
            fakeApp.draftTarget = "/flake#alpha";
            fakeChanges.calls = [];
            fakeChanges.scoped = {};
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
            compare(Object.keys(fakeApp.unstagedDrafts), ["specialisation:travel:option:a.enable"]);

            page.stage();
            compare(fakeChanges.calls, [["a.enable", "maybe", "travel", ""]]);
        }

        function test_typedTextStaysWithItsTarget(): void {
            const page = opened();
            page.edit("maybe");

            fakeApp.draftTarget = "/flake#beta";
            page.show("a.enable", "");
            compare(page.editText, "false");
            compare(fakeApp.unstagedDrafts, {});

            fakeApp.draftTarget = "/flake#alpha";
            page.show("a.enable", "");
            compare(page.editText, "maybe");

            page.revert();
            compare(page.editText, "false");
            compare(fakeApp.unstagedDrafts, {});
        }

        function test_aDraftDoesNotReplaceTheScopeThatWasAskedFor(): void {
            const page = opened();
            page.edit("maybe");
            page.show("a.enable", "gaming");
            compare(page.specialisation, "gaming");
            compare(page.editText, "true");
            verify(!page.dirty);
        }

        function test_aStagedSecretReplacesWhatWasTyped(): void {
            const page = opened();
            page.show("a.names", "");
            const action = findChild(page, "useSecret");
            verify(action.visible);
            page.edit("typed");
            action.staged();
            verify(!page.dirty);
            compare(fakeApp.unstagedDrafts, {});

            page.chooseScope("", "alpha");
            verify(!action.visible);
        }

        function test_aTemplateWithoutEntriesNamesNoButton(): void {
            const page = opened();
            verify(!page.templateHint.includes("Edit Entries"));
        }

        function test_aScopeWithADraftOfItsOwnKeepsIt(): void {
            const page = opened();
            page.edit("general");
            page.show("a.enable", "gaming");
            page.edit("inner");
            page.chooseScope("", "");
            compare(page.editText, "general");
            page.chooseScope("gaming", "");
            compare(page.editText, "inner");
        }

        function test_aListKeepsItsPriority(): void {
            const page = opened();
            page.show("a.names", "gaming");
            verify(findChild(page, "priorityBox").visible);
        }

        function test_anotherOptionDoesNotKeepThePriorityAndHost(): void {
            const page = opened();
            fakeChanges.scoped = {
                "a.forced": {
                    mode: "expression",
                    priority: "force",
                    host: "alpha"
                }
            };
            page.show("a.forced", "");
            compare([page.inputMode, page.priority, page.scopeHost], ["expression", "force", "alpha"]);
            page.show("a.enable", "");
            compare([page.inputMode, page.priority, page.scopeHost], ["typed", "", ""]);
            page.show("a.forced", "");
            compare([page.inputMode, page.priority, page.scopeHost], ["expression", "force", "alpha"]);
        }

        function test_aDraftSurvivesAVisitToAnotherOption(): void {
            const page = opened();
            page.edit("maybe");
            page.show("a.names", "");
            verify(!page.dirty);
            page.show("a.enable", "");
            compare(page.editText, "maybe");
            verify(page.dirty);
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
