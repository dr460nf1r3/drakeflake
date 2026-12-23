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
        property int retargets: 0
        property var capabilities: ({
                default_flake: "/etc/nixos"
            })

        signal state_changed

        function retarget(flake: string, host: string, managed: string): void {
            fakeSystem.retargets += 1;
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

        function hostField(section: var): var {
            return findChild(section, "settingsHost");
        }

        function test_startsWithTheTargetHost(): void {
            const section = createTemporaryObject(sectionComponent, root);
            compare(hostField(section).text, "alpha");
        }

        function test_followsAHostChangedElsewhere(): void {
            const section = createTemporaryObject(sectionComponent, root);
            fakeSystem.moveTo("beta");
            compare(hostField(section).text, "beta");
        }

        function test_keepsTypingOnAnUnrelatedNotify(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const box = hostField(section);
            box.text = "gamma";
            fakeSystem.state_changed();
            compare(box.text, "gamma");
        }

        function test_aPickedHostIsWrittenIntoTheField(): void {
            const section = createTemporaryObject(sectionComponent, root);
            findChild(section, "settingsHosts").picked("beta");
            compare(hostField(section).text, "beta");
        }

        function test_enterWithoutAFlakeDoesNotRetarget(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const flake = findChild(section, "settingsFlake");
            const output = findChild(section, "settingsOutput");
            fakeSystem.retargets = 0;
            flake.text = "  ";
            flake.accepted();
            output.accepted();
            compare(fakeSystem.retargets, 0);
            flake.text = "/etc/nixos";
            output.accepted();
            compare(fakeSystem.retargets, 1);
        }

        name: "SystemSectionTests"
        when: windowShown
    }
}
