import QtQuick
import QtTest

import "../src/qml/pages/settings"

Item {
    id: root

    width: 800
    height: 600

    FakeModel {
        id: fakeSystem

        property string host: "alpha"
        property var hosts: fakeSystem.like("hosts", [
            {
                name: "alpha",
                kind: "nixos"
            },
            {
                name: "beta",
                kind: "nixos"
            },
            {
                name: "alice@alpha",
                kind: "home"
            }
        ])
        property string flake: "/etc/nixos"
        property string kind: "nixos"
        property string managed_path: "/etc/nixos/drakeflake.nix"
        property string managed_setting: ""
        property string target_error: ""
        property bool running: false
        property string refusal: ""
        property int retargets: 0
        property string askedKind: ""
        property var capabilities: fakeSystem.like("capabilities", {
            default_flake: "/etc/nixos"
        })

        signal state_changed

        function retarget(flake: string, host: string, managed: string, kind: string): string {
            fakeSystem.retargets += 1;
            fakeSystem.askedKind = kind;
            return fakeSystem.refusal;
        }

        function reload(): void {
        }

        function rebuild_caches(): void {
        }

        function moveTo(name: string): void {
            fakeSystem.host = name;
            fakeSystem.state_changed();
        }

        of: "SystemModel"
        helpers: ["refusal", "retargets", "askedKind", "moveTo"]
    }

    FakeModel {
        id: fakeSetup

        function normalize_folder(path: string): string {
            return path;
        }

        of: "SetupModel"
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
            fakeSystem.flake = "/etc/nixos";
            fakeSystem.host = "alpha";
            fakeSystem.managed_setting = "";
            fakeSystem.running = false;
            fakeSystem.refusal = "";
            fakeSystem.retargets = 0;
        }

        function type(field: var, text: string): void {
            field.forceActiveFocus();
            field.selectAll();
            for (const letter of text)
                keyClick(letter);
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

        function test_keepsTypingOnAnUnrelatedNotify_data(): var {
            return [
                {
                    tag: "settingsFlake"
                },
                {
                    tag: "settingsHost"
                },
                {
                    tag: "settingsOutput"
                }
            ];
        }

        function test_keepsTypingOnAnUnrelatedNotify(data: var): void {
            const section = createTemporaryObject(sectionComponent, root);
            const box = findChild(section, data.tag);
            type(box, "gamma");
            // The three share one notify signal in the model, so it fires for unchanged values too.
            fakeSystem.flakeChanged();
            fakeSystem.hostChanged();
            fakeSystem.managed_settingChanged();
            fakeSystem.state_changed();
            compare(box.text, "gamma");
        }

        function test_anotherTargetReplacesEveryField(): void {
            const section = createTemporaryObject(sectionComponent, root);
            section.setFlake("/srv/alpha");
            section.setOutput("/srv/alpha/modules/");
            type(findChild(section, "settingsOutput"), "x");
            fakeSystem.managed_setting = "/srv/beta/modules/";
            fakeSystem.flake = "/srv/beta";
            fakeSystem.moveTo("beta");
            compare(findChild(section, "settingsFlake").text, "/srv/beta");
            compare(hostField(section).text, "beta");
            compare(findChild(section, "settingsOutput").text, "/srv/beta/modules/");
        }

        function test_aRefusalIsShownAndTheTypedTextStays(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const output = findChild(section, "settingsOutput");
            type(output, "relative.nix");
            fakeSystem.refusal = "must be absolute";
            output.accepted();
            verify(findChild(section, "settingsRefusal").visible);
            verify(findChild(section, "settingsRefusal").text.includes("must be absolute"));
            compare(output.text, "relative.nix");
            fakeSystem.moveTo("beta");
            verify(!findChild(section, "settingsRefusal").visible);
        }

        function test_nothingSwitchesDuringAnApply(): void {
            const section = createTemporaryObject(sectionComponent, root);
            fakeSystem.running = true;
            verify(!section.canUse);
            hostField(section).accepted();
            compare(fakeSystem.retargets, 0);
        }

        function test_aPickedHostIsWrittenIntoTheField(): void {
            const section = createTemporaryObject(sectionComponent, root);
            findChild(section, "settingsHosts").picked("nixos:beta");
            compare(hostField(section).text, "beta");
            hostField(section).accepted();
            compare(fakeSystem.askedKind, "nixos");
        }

        function test_aTypedHostHasNoKind(): void {
            const section = createTemporaryObject(sectionComponent, root);
            type(hostField(section), "gamma");
            hostField(section).accepted();
            compare(fakeSystem.askedKind, "");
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
