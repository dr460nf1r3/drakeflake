import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/main"

Item {
    id: root

    // Kirigami asks this for the overlay, and a dialog without one shrinks until its layout never settles.
    function applicationWindow(): var {
        return {
            overlay: root.Controls.Overlay.overlay
        };
    }

    width: 600
    height: 400

    FakeModel {
        id: fakeSystem

        property real guard_until: 0
        property var answers: []

        function answer_guard(keep: bool): void {
            fakeSystem.answers = fakeSystem.answers.concat([keep]);
            fakeSystem.guard_until = 0;
        }

        of: "SystemModel"
        helpers: ["answers"]
    }

    SafetyTimer {
        id: timer

        system: fakeSystem
    }

    TestCase {
        function init(): void {
            failOnWarning(/loop/);
            fakeSystem.guard_until = 0;
            fakeSystem.answers = [];
            tryCompare(timer.dialog, "visible", false);
        }

        function wait_for(seconds: real): void {
            fakeSystem.guard_until = Date.now() / 1000 + seconds;
            tryCompare(timer.dialog, "opened", true);
        }

        function test_itShowsTheTimeThatIsLeft(): void {
            wait_for(100);
            verify(timer.remaining > 95 && timer.remaining <= 100);
            verify(timer.dialog.subtitle.includes(timer.remaining));
        }

        function test_bothAnswersReachTheSystem_data(): var {
            return [
                {
                    tag: "back",
                    action: 1,
                    keep: false
                },
                {
                    tag: "keep",
                    action: 0,
                    keep: true
                }
            ];
        }

        function test_bothAnswersReachTheSystem(data: var): void {
            wait_for(100);
            timer.dialog.customFooterActions[data.action].trigger();
            compare(fakeSystem.answers, [data.keep]);
            tryCompare(timer.dialog, "visible", false);
        }

        function test_afterTheTimeNothingCanBeKept(): void {
            wait_for(0.5);
            tryCompare(timer, "remaining", 0);
            verify(timer.dialog.customFooterActions.every(action => !action.enabled));
            verify(timer.dialog.visible);
        }

        function test_theEndOfTheRunClosesIt(): void {
            wait_for(100);
            fakeSystem.guard_until = 0;
            tryCompare(timer.dialog, "visible", false);
            compare(fakeSystem.answers, []);
        }

        name: "SafetyTimer"
        when: windowShown
    }
}
