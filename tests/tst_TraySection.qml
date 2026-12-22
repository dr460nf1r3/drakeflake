import QtQuick
import QtTest

import "../src/qml/pages/settings"

Item {
    id: root

    width: 900
    height: 600

    QtObject {
        id: fakeSettings

        property bool tray_autostart: false
        property var tray_settings: ({
                updates: true,
                check_hours: 6,
                watch_flake: false,
                health_minutes: 1
            })
        property string lastInterval: ""
        property int lastValue: 0

        function set_tray_autostart(on: bool): void {
        }

        function set_tray_report(name: string, on: bool): void {
        }

        function start_tray(): void {
        }

        function set_tray_interval(name: string, value: int): void {
            fakeSettings.lastInterval = name;
            fakeSettings.lastValue = value;
        }
    }

    Component {
        id: sectionComponent

        TraySection {
            width: 800
            labelColumnWidth: 100
            macos: false
            settingsModel: fakeSettings
        }
    }

    TestCase {
        function test_unitIsPartOfTheField(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const hours = findChild(section, "trayHours");
            const minutes = findChild(section, "trayMinutes");
            compare(hours.displayText, "6 hours");
            compare(minutes.displayText, "1 minute");
            compare(hours.textFromValue(1, hours.locale), "1 hour");
            compare(minutes.textFromValue(5, minutes.locale), "5 minutes");
        }

        function test_typedTextKeepsTheNumber(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const hours = findChild(section, "trayHours");
            compare(hours.valueFromText("12 hours", hours.locale), 12);
            compare(hours.valueFromText("24", hours.locale), 24);
            compare(hours.valueFromText("hours", hours.locale), 6);
        }

        name: "TraySectionTests"
        when: windowShown
    }
}
