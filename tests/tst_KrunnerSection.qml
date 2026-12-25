import QtQuick
import QtTest

import "../src/qml/pages/settings"

Item {
    id: root

    width: 900
    height: 600

    FakeModel {
        id: fakeSettings

        property bool installed: false

        function krunner_installed(): bool {
            return fakeSettings.installed;
        }

        of: "SettingsModel"
        helpers: ["installed"]
    }

    Component {
        id: sectionComponent

        KrunnerSection {
            width: 800
            labelColumnWidth: 120
            settingsModel: fakeSettings
        }
    }

    TestCase {
        function shown(installed: bool): string {
            fakeSettings.installed = installed;
            const section = createTemporaryObject(sectionComponent, root);
            return findChild(section, "krunnerState").text;
        }

        function test_itSaysWhetherThePluginIsInstalled_data(): var {
            return [
                {
                    tag: "installed",
                    installed: true,
                    start: "Installed."
                },
                {
                    tag: "missing",
                    installed: false,
                    start: "Not installed."
                }
            ];
        }

        function test_itSaysWhetherThePluginIsInstalled(data): void {
            const text = shown(data.installed);
            verify(text.startsWith(data.start), text);
            verify(text.includes("Plasma Search"), text);
        }

        name: "KrunnerSection"
        when: windowShown
    }
}
