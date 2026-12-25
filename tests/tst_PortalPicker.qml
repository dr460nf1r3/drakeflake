import QtQuick
import QtTest

import "../src/qml/components"

Item {
    id: root

    width: 200
    height: 200

    FakeModel {
        id: fakeSetup

        property var picked: null
        property var folderCalls: []
        property var fileCalls: []

        signal state_changed

        function pick_folder(purpose: string, title: string, folder: string): void {
            fakeSetup.folderCalls.push([purpose, title, folder]);
        }

        function pick_save_file(purpose: string, title: string, folder: string, name: string): void {
            fakeSetup.fileCalls.push([purpose, title, folder, name]);
        }

        of: "SetupModel"
        helpers: ["folderCalls", "fileCalls"]
    }

    Component {
        id: portalPickerComponent

        PortalPicker {
        }
    }

    SignalSpy {
        id: pickedSpy

        signalName: "picked"
    }

    TestCase {
        function init(): void {
            fakeSetup.picked = null;
            fakeSetup.folderCalls = [];
            fakeSetup.fileCalls = [];
        }

        function pickerFor(folder: var): var {
            let picker = createTemporaryObject(portalPickerComponent, root, {
                setupModel: fakeSetup,
                purpose: "import",
                title: "Pick",
                folder: folder,
                suggestedName: "drakeflake.nix",
                startFolder: "/tmp"
            });
            verify(!!picker, "Component exists");
            return picker;
        }

        function test_openFolderRoutes(): void {
            let picker = pickerFor(true);
            picker.open();
            compare(fakeSetup.folderCalls.length, 1);
            compare(fakeSetup.folderCalls[0][0], "import");
            compare(fakeSetup.folderCalls[0][1], "Pick");
            compare(fakeSetup.folderCalls[0][2], "/tmp");
            compare(fakeSetup.fileCalls.length, 0);
        }

        function test_openFileRoutes(): void {
            let picker = pickerFor(false);
            picker.open();
            compare(fakeSetup.fileCalls.length, 1);
            compare(fakeSetup.fileCalls[0][0], "import");
            compare(fakeSetup.fileCalls[0][3], "drakeflake.nix");
            compare(fakeSetup.folderCalls.length, 0);
        }

        function test_localPathDecodes(): void {
            let picker = pickerFor(true);
            compare(picker.localPath("file:///a%20b/c.nix"), "/a b/c.nix");
        }

        function test_folderUrlEncodesThePath(): void {
            let picker = pickerFor(true);
            compare(picker.folderUrl("/a b/#1?%"), "file:///a%20b/%231%3F%25");
            compare(picker.localPath(picker.folderUrl("/a b/#1?%")), "/a b/#1?%");
            compare(picker.folderUrl(""), "");
        }

        function test_staleReplyIgnored(): void {
            fakeSetup.picked = {
                serial: 5,
                purpose: "import",
                path: "/stale"
            };
            let picker = createTemporaryObject(portalPickerComponent, root, {
                setupModel: fakeSetup,
                purpose: "import",
                title: "Pick",
                folder: true,
                suggestedName: "drakeflake.nix",
                startFolder: "/tmp"
            });
            verify(!!picker, "Component exists");
            pickedSpy.target = picker;
            pickedSpy.clear();
            fakeSetup.state_changed();
            compare(pickedSpy.count, 0);
        }

        function test_foreignReplyIgnored(): void {
            let picker = pickerFor(true);
            pickedSpy.target = picker;
            pickedSpy.clear();
            fakeSetup.picked = {
                serial: 1,
                purpose: "other",
                path: "/foreign"
            };
            fakeSetup.state_changed();
            compare(pickedSpy.count, 0);
        }

        function test_freshReplyPickedOnce(): void {
            let picker = pickerFor(true);
            pickedSpy.target = picker;
            pickedSpy.clear();
            fakeSetup.picked = {
                serial: 2,
                purpose: "import",
                path: "/flake"
            };
            fakeSetup.state_changed();
            tryCompare(pickedSpy, "count", 1);
            compare(pickedSpy.signalArguments[0][0], "/flake");
            fakeSetup.state_changed();
            compare(pickedSpy.count, 1);
        }

        function test_nullReplyIgnored(): void {
            let picker = pickerFor(true);
            pickedSpy.target = picker;
            pickedSpy.clear();
            fakeSetup.picked = null;
            fakeSetup.state_changed();
            compare(pickedSpy.count, 0);
        }

        function test_pathlessReplyConsumesSerial(): void {
            let picker = pickerFor(true);
            pickedSpy.target = picker;
            pickedSpy.clear();
            fakeSetup.picked = {
                serial: 3,
                purpose: "import"
            };
            fakeSetup.state_changed();
            compare(pickedSpy.count, 0);
            fakeSetup.picked = {
                serial: 3,
                purpose: "import",
                path: "/late"
            };
            fakeSetup.state_changed();
            compare(pickedSpy.count, 0);
        }

        function test_theFallbackSuggestsTheName(): void {
            const picker = pickerFor(false);
            fakeSetup.picked = {
                serial: 4,
                purpose: "import",
                error: "no portal"
            };
            fakeSetup.state_changed();
            const dialog = Array.from(picker.resources).find(each => each.objectName === "fileFallback");
            tryCompare(dialog, "visible", true);
            compare(dialog.selectedFile.toString(), "file:///tmp/drakeflake.nix");
            dialog.close();
        }

        name: "PortalPickerTests"
        when: windowShown
    }
}
