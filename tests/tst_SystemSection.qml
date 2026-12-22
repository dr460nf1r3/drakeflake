import QtQuick
import QtTest

import "../src/qml/pages/settings"

Item {
    id: root

    width: 800
    height: 600

    QtObject {
        id: fakeSystem

        property string host: "alpha"
        property var hosts: [
            {
                name: "alpha"
            },
            {
                name: "beta"
            }
        ]
        property string flake: "/etc/nixos"
        property string kind: "nixos"
        property string managed_path: "/etc/nixos/drakeflake.nix"
        property string managed_setting: ""
        property string target_error: ""
        property var capabilities: ({
                default_flake: "/etc/nixos"
            })

        signal state_changed

        function retarget(flake: string, host: string, managed: string): void {
        }

        function reload(): void {
        }

        function rebuild_caches(): void {
        }

        function moveTo(name: string): void {
            fakeSystem.host = name;
            fakeSystem.state_changed();
        }
    }

    QtObject {
        id: fakeSetup

        function normalize_folder(path: string): string {
            return path;
        }
    }

    Component {
        id: sectionComponent

        SystemSection {
            width: 700
            labelColumnWidth: 100
            system: fakeSystem
            setupModel: fakeSetup
        }
    }

    TestCase {
        function init(): void {
            fakeSystem.host = "alpha";
        }

        function hostBox(section: var): var {
            return findChild(section, "settingsHost");
        }

        function test_startsWithTheTargetHost(): void {
            const section = createTemporaryObject(sectionComponent, root);
            compare(hostBox(section).editText, "alpha");
        }

        function test_followsAHostChangedElsewhere(): void {
            const section = createTemporaryObject(sectionComponent, root);
            fakeSystem.moveTo("beta");
            compare(hostBox(section).editText, "beta");
        }

        function test_keepsTypingOnAnUnrelatedNotify(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const box = hostBox(section);
            box.editText = "gamma";
            fakeSystem.state_changed();
            compare(box.editText, "gamma");
        }

        name: "SystemSectionTests"
        when: windowShown
    }
}
