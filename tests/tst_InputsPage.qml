import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    width: 900
    height: 700

    QtObject {
        id: fakeInputs

        property var inputs: []
        property string error: ""
        property bool checking: false
        property bool previewing: false
        property var preview: null
        property var guided: ({
                state: "ready",
                step: "apply",
                changes: [],
                cut: false,
                note: "",
                commit: "",
                undo_failed: false,
                can_put_back: false
            })

        function load(check: bool): void {
        }

        function preview_update(): void {
            fakeInputs.previewing = true;
        }
    }

    QtObject {
        id: fakeSystem

        property bool running: false
        property bool lock_updated: false
        property bool target_ready: true
        property string last_result: ""
        property var capabilities: ({
                rebuild: ["build", "switch"]
            })

        signal state_changed

        function update_lock(names: var): string {
            fakeSystem.running = true;
            return "";
        }

        function finish(result: string, updated: bool): void {
            fakeSystem.running = false;
            fakeSystem.last_result = result;
            fakeSystem.lock_updated = updated;
            fakeSystem.state_changed();
        }
    }

    QtObject {
        id: fakeStack

        property var items: []
        readonly property int depth: fakeStack.items.length

        function push(page: var): void {
            fakeStack.items = fakeStack.items.concat([page]);
        }

        function pop(page: var): void {
            fakeStack.items = fakeStack.items.slice(0, fakeStack.items.indexOf(page) + 1);
        }
    }

    FakePins {
        id: fakePins
    }

    QtObject {
        id: fakeApp

        readonly property var inputsModel: fakeInputs
        readonly property var systemModel: fakeSystem
        readonly property var pageStack: fakeStack
        readonly property var pinsModel: fakePins
        readonly property var changeModel: ({
                revision: 0,
                source_list: () => []
            })

        function createPage(component: Component): var {
            return component.createObject(root);
        }
    }

    Component {
        id: pageComponent

        InputsPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        id: testCase

        property var page: null

        function init(): void {
            fakeInputs.error = "";
            fakeInputs.previewing = false;
            testCase.page = createTemporaryObject(pageComponent, root);
            fakeStack.items = [testCase.page];
        }

        function test_an_update_without_updates_says_so(): void {
            const message = findChild(testCase.page, "nothingUpdated");
            testCase.page.update([]);
            fakeSystem.finish("ok", false);
            verify(message.visible);

            testCase.page.update([]);
            verify(!message.visible);
            fakeSystem.finish("ok", true);
            verify(!message.visible);
        }

        function test_only_a_failed_update_is_reported_as_failed(): void {
            const message = findChild(testCase.page, "inputsMessage");
            testCase.page.update([]);
            fakeSystem.finish("cancelled", false);
            verify(!message.visible);

            testCase.page.update([]);
            fakeSystem.finish("failed", false);
            verify(message.visible);
        }

        function test_the_preview_takes_the_place_of_the_guided_update(): void {
            testCase.page.showGuided();
            compare(fakeStack.items[1].title, "Guided Update");
            testCase.page.showPreview();
            compare(fakeStack.depth, 2);
            compare(fakeStack.items[1].title, "Update Preview");
        }

        name: "InputsPage"
        when: windowShown
    }
}
