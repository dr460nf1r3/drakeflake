import QtQuick
import QtTest

import "../src/qml/pages/packages"

Item {
    id: root

    width: 800
    height: 600

    FakeModel {
        id: fakePackages

        property bool command_mode: false
        property int size: 0
        property int total: 0
        property int installed_count: 0
        property string package_set: ""
        property bool set_loading: false
        property string set_error: ""
        property string command_state: ""
        property string command_error: ""
        readonly property int revision: 0

        function problems(attr: string): var {
            return fakePackages.like("problems", []);
        }

        function search(query: string): void {
        }

        function set_command_mode(on: bool): void {
            command_mode = on;
        }

        function set_package_set(name: string): void {
            package_set = name;
        }

        function download_command_index(): void {
        }

        of: "PackageModel"
    }

    Component {
        id: barComponent

        PackageSearchBar {
            width: 700
            query: ""
            onlyInstalled: false
            setList: []
            stageError: ""
        }
    }

    SignalSpy {
        id: dismissSpy

        signalName: "stageErrorDismissed"
    }

    TestCase {
        function barWith(packages: var, stageError: string): var {
            let bar = createTemporaryObject(barComponent, root, {
                packages: packages,
                stageError: stageError
            });
            verify(!!bar, "Component exists");
            return bar;
        }

        function test_stageErrorShowsAgainAfterDismiss(): void {
            let bar = barWith(fakePackages, "first error");
            let message = findChild(bar, "stageMessage");
            verify(message.visible);
            dismissSpy.target = bar;
            dismissSpy.clear();
            message.actions[0].trigger();
            compare(dismissSpy.count, 1);
            bar.stageError = "";
            verify(!message.visible);
            bar.stageError = "second error";
            verify(message.visible, "a second error stays hidden after the first was dismissed");
            verify(message.text.indexOf("second error") >= 0, message.text);
        }

        function test_aFailedDownloadIsExplainedAndOfferedAgain(): void {
            const bar = barWith(fakePackages, "");
            const error = findChild(bar, "commandError");
            const download = findChild(bar, "commandDownload");
            fakePackages.command_mode = true;
            fakePackages.command_state = "missing-index";
            verify(download.visible && !error.visible);
            fakePackages.command_error = "no <net>";
            verify(download.visible && error.visible);
            verify(error.text.includes("&lt;net&gt;"), error.text);
            fakePackages.command_mode = false;
            fakePackages.command_state = "";
            fakePackages.command_error = "";
        }

        function test_theErrorOfASetIsLeftToAnEmptyPage(): void {
            const bar = barWith(fakePackages, "");
            const error = findChild(bar, "setError");
            fakePackages.set_error = "no set";
            verify(error.visible);
            bar.listed = false;
            verify(!error.visible);
            fakePackages.set_error = "";
        }

        function test_noMessageWithoutError(): void {
            let bar = barWith(fakePackages, "");
            verify(!findChild(bar, "stageMessage").visible);
        }

        name: "PackageSearchBarTests"
        when: windowShown
    }
}
