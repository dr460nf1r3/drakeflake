import QtQuick
import QtTest

import "../src/qml/pages/inputs"

Item {
    id: root

    property string section: ""

    width: 800
    height: 600

    QtObject {
        id: fakeModel

        property bool previewing: false
        property var preview: null
        property int previews: 0
        readonly property FakeCaches caches: FakeCaches {
        }

        function preview_update(): void {
            fakeModel.previews += 1;
        }
    }

    QtObject {
        id: fakeApp

        readonly property var inputsModel: fakeModel
        readonly property var pageStack: null
        readonly property QtObject systemModel: QtObject {
            property bool target_ready: true
            readonly property var capabilities: ({
                    whole_system: true
                })
        }

        function showSection(name: string): void {
            root.section = name;
        }
    }

    Component {
        id: pageComponent

        UpdatePreviewPage {
            app: fakeApp
            busy: false
            width: root.width
            height: root.height
        }
    }

    TestCase {
        function show(preview: var): var {
            fakeModel.preview = preview;
            const page = createTemporaryObject(pageComponent, root);
            verify(page !== null);
            return page;
        }

        function preview(properties: var): var {
            return Object.assign({
                error: "",
                moved: [
                    {
                        input: "nixpkgs",
                        from: "aaaaaaaaaaaaaaaa",
                        to: "bbbbbbbbbbbbbbbb"
                    }
                ],
                changes: [
                    {
                        name: "firefox",
                        old: ["145.0"],
                        new: ["146.0"],
                        built: true
                    }
                ],
                built: [
                    {
                        name: "firefox 146.0",
                        seconds: 5400
                    },
                    {
                        name: "zfs 2.5.0",
                        seconds: null
                    }
                ],
                generated: 3,
                fetched: 35,
                download: "6.9 MiB",
                unpacked: "47.8 MiB"
            }, properties);
        }

        function test_aPreviewNamesTheVersions(): void {
            const page = show(preview({}));
            const summary = findChild(page, "previewSummary").text;
            verify(summary.includes("6.9 MiB") && summary.includes("47.8 MiB"), summary);
            compare(findChild(findChild(page, "changeRow"), "changeText").text, "145.0 → 146.0");
            verify(findChild(findChild(page, "changeRow"), "builtTag").visible);
            compare(findChild(findChild(page, "movedRow"), "changeText").text, "aaaaaaaaaaaa → bbbbbbbbbbbb");
            verify(!findChild(page, "previewOtherHost").visible);
            compare(findChild(page, "previewBuilt").text, "firefox 146.0 (the last build took 1 h 30 min)\nzfs 2.5.0");
        }

        function test_anotherHostHasNoOldVersions(): void {
            const page = show(preview({
                changes: null
            }));
            verify(findChild(page, "changeRow") === null);
            verify(findChild(page, "previewOtherHost").visible);
        }

        function test_nothingToDo(): void {
            const page = show(preview({
                moved: [],
                changes: [],
                built: [],
                generated: 0,
                fetched: 0
            }));
            verify(findChild(page, "previewSummary").text.includes("up to date"));
            verify(!findChild(page, "previewNoInputs").visible);
        }

        function test_movedInputsAreAnUpdateWithNothingToBuild(): void {
            const page = show(preview({
                changes: [],
                built: [],
                generated: 0,
                fetched: 0
            }));
            const summary = findChild(page, "previewSummary").text;
            verify(summary.includes("have updates"), summary);
        }

        function test_onePathIsNoPlural(): void {
            const page = show(preview({
                fetched: 1
            }));
            const summary = findChild(page, "previewSummary").text;
            verify(summary.includes("in 1 store path."), summary);
        }

        function test_aDroppedPreviewCanBeStarted(): void {
            const page = show(preview({}));
            verify(!findChild(page, "previewMissing").visible);

            fakeModel.preview = null;
            const missing = findChild(page, "previewMissing");
            verify(missing.visible);
            fakeModel.previews = 0;
            missing.helpfulAction.trigger();
            compare(fakeModel.previews, 1);

            fakeApp.systemModel.target_ready = false;
            verify(!missing.helpfulAction.enabled);
            fakeApp.systemModel.target_ready = true;
        }

        function test_aFailedPreviewCanBeRepeated(): void {
            const page = show({
                error: "offline",
                config_fails: false
            });
            const actions = findChild(page, "previewError").actions;
            verify(!actions.find(action => action.objectName === "previewAssistant").visible);
            fakeModel.previews = 0;
            actions.find(action => action.objectName === "previewAgain").trigger();
            compare(fakeModel.previews, 1);
        }

        function test_anErrorIsEscaped(): void {
            const page = show({
                error: "attribute <b> missing",
                config_fails: true
            });
            verify(findChild(page, "previewError").visible);
            verify(findChild(page, "previewError").text.includes("&lt;b&gt;"));
            verify(!findChild(page, "previewSummary").visible);
            const assistant = findChild(page, "previewError").actions.find(action => action.objectName === "previewAssistant");
            verify(assistant.visible);
            assistant.trigger();
            compare(root.section, "upgrade");
        }

        name: "UpdatePreviewPage"
        when: windowShown
    }
}
