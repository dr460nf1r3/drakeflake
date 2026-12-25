import QtQuick
import QtTest

import "../src/qml/pages/settings"

Item {
    id: root

    width: 900
    height: 600

    Component {
        id: sectionComponent

        KrunnerSection {
            width: 800
            labelColumnWidth: 120
        }
    }

    TestCase {
        function shown(installed: bool): string {
            const section = createTemporaryObject(sectionComponent, root, {
                settingsModel: {
                    krunner_installed: () => installed
                }
            });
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
