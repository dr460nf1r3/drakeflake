import QtQuick
import QtTest

import "../src/qml/pages/settings"

Item {
    id: root

    width: 900
    height: 600

    FakeModel {
        id: fakePulls

        property var settings: fakePulls.like("settings", {
            check: "app_tray",
            check_minutes: 60,
            github_login: false
        })
        property var calls: []

        function set_check(name: string): string {
            fakePulls.calls = fakePulls.calls.concat([name]);
            return "";
        }

        function set_github_login(enabled: bool): void {
            fakePulls.calls = fakePulls.calls.concat([enabled]);
        }

        function set_check_minutes(minutes: int): string {
            fakePulls.calls = fakePulls.calls.concat([minutes]);
            return "refused";
        }

        of: "PullsModel"
        helpers: ["calls"]
    }

    PullsSection {
        id: section

        width: 800
        labelColumnWidth: 120
        pullsModel: fakePulls
    }

    TestCase {
        function init(): void {
            fakePulls.calls = [];
            section.error = "";
        }

        function test_theChoiceIsStored(): void {
            findChild(section, "pullsCheck").picked("app");
            compare(fakePulls.calls, ["app"]);
        }

        function test_aRefusedIntervalIsShown(): void {
            const minutes = findChild(section, "pullsMinutes");
            compare(minutes.value, 60);
            minutes.increase();
            minutes.valueModified();
            compare(fakePulls.calls, [75]);
            const error = findChild(section, "pullsSettingError");
            verify(error.visible);
            compare(error.problem, "refused");
        }

        function test_theLoginIsOffUntilChosen(): void {
            const login = findChild(section, "pullsLogin");
            verify(!login.checked);
            login.toggle();
            login.toggled();
            compare(fakePulls.calls, [true]);
        }

        function test_theIntervalNeedsAutomaticChecks(): void {
            fakePulls.settings = {
                check: "off",
                check_minutes: 60,
                github_login: false
            };
            verify(!findChild(section, "pullsMinutes").enabled);
        }

        name: "PullsSection"
        when: windowShown
    }
}
