import QtQuick
import QtTest

import "../src/qml/pages/settings"

Item {
    id: root

    width: 900
    height: 600

    FakeModel {
        id: fakeSettings

        property bool tray_autostart: false
        property var tray_settings: fakeSettings.like("tray_settings", {
            updates: true,
            check_hours: 6,
            watch_flake: false,
            health_minutes: 1
        })
        property string lastInterval: ""
        property string lastReport: ""
        property bool trayLock: false
        property int starts: 0

        function set_tray_autostart(on: bool): void {
        }

        function set_tray_report(name: string, on: bool): void {
            fakeSettings.lastReport = name + " " + on;
        }

        function start_tray(): void {
            fakeSettings.starts++;
        }

        function tray_running(): bool {
            return fakeSettings.trayLock;
        }

        function set_tray_interval(name: string, value: int): string {
            fakeSettings.lastInterval = name;
            return value === 13 ? "13 is <b>refused</b>" : "";
        }

        of: "SettingsModel"
        helpers: ["lastInterval", "lastReport", "trayLock", "starts"]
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

        function test_aRefusedIntervalSaysWhy(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const hours = findChild(section, "trayHours");
            const error = findChild(section, "trayIntervalError");
            verify(!error.visible);
            hours.value = 13;
            hours.valueModified();
            compare(fakeSettings.lastInterval, "check_hours");
            verify(error.visible);
            compare(error.text, "<span>13 is &lt;b&gt;refused&lt;/b&gt;</span>");
            hours.value = 12;
            hours.valueModified();
            verify(!error.visible);
        }

        function test_aStartedTrayIsShownAsRunning(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const button = findChild(section, "trayStart");
            const offer = button.text;
            verify(button.enabled);
            button.clicked();
            compare(fakeSettings.starts, 1);

            fakeSettings.trayLock = true;
            tryVerify(() => !button.enabled && button.text !== offer);
            fakeSettings.trayLock = false;
            tryCompare(button, "text", offer);
        }

        function test_theRemoteIsOnlyCheckedWhenAsked(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const remote = findChild(section, "trayRemote");
            verify(!remote.checked);
            remote.toggle();
            remote.toggled();
            compare(fakeSettings.lastReport, "remote true");
        }

        function test_theIntervalIsOffWithoutACheck(): void {
            const section = createTemporaryObject(sectionComponent, root);
            const hours = findChild(section, "trayHours");
            verify(hours.enabled);
            findChild(section, "trayUpdates").checked = false;
            verify(!hours.enabled);
            findChild(section, "trayRemote").checked = true;
            verify(hours.enabled);
        }

        name: "TraySectionTests"
        when: windowShown
    }
}
