import QtQuick
import QtTest

import "../src/qml/pages/fleet"

Item {
    id: root

    width: 1100
    height: 900

    FakeFleet {
        id: fakeFleet
    }

    Component {
        id: sheetComponent

        DeploySheet {
            fleet: fakeFleet
        }
    }

    TestCase {
        function init(): void {
            fakeFleet.reset();
        }

        function opened(names: var): var {
            const sheet = createTemporaryObject(sheetComponent, root);
            sheet.show(names);
            tryCompare(sheet, "opened", true);
            return sheet;
        }

        function command(sheet: var): string {
            return findChild(sheet.contentItem, "deployCommand").text;
        }

        function test_keysOnlyIsAGoalOfTheSheet(): void {
            const sheet = opened(["alpha"]);
            const keys = findChild(sheet.contentItem, "deploy_upload_keys");
            verify(keys.enabled);

            findChild(sheet.contentItem, "deployGoal").picked("upload_keys");

            compare(command(sheet), "colmena --color never apply --verbose --on alpha upload-keys");
            verify(!keys.enabled, "keys only can still turn off the keys");
            compare(findChild(sheet.contentItem, "deploySummary_alpha").text, "upload keys");
        }

        // colmena refuses `--no-keys` with the keys-only goal, so the flag never reaches its command.
        function test_keysOnlyDropsNoKeys(): void {
            fakeFleet.defaults = {
                goal: "switch",
                upload_keys: false,
                nix_options: []
            };
            const sheet = opened(["alpha"]);
            compare(command(sheet), "colmena --color never apply --verbose --no-keys --on alpha switch");

            findChild(sheet.contentItem, "deployGoal").picked("upload_keys");

            compare(command(sheet), "colmena --color never apply --verbose --on alpha upload-keys");
        }

        function test_oneNodeUploadsOnlyItsKeys(): void {
            const sheet = opened([]);
            findChild(sheet.contentItem, "deployChange_beta").clicked();
            findChild(sheet.contentItem, "deployGoal_beta").picked("upload_keys");

            compare(command(sheet), "colmena --color never apply --verbose --on alpha switch\ncolmena --color never apply --verbose --on beta upload-keys");
            verify(!findChild(sheet.contentItem, "deployBuildOn_beta").enabled, "keys only still offers a build location");
            verify(!findChild(sheet.contentItem, "deploy_gzip_beta").enabled, "keys only still offers compression");
            verify(findChild(sheet.contentItem, "deployOwn_beta").visible);
        }

        function test_aRebootOfOneNodeWarnsAndMakesItsOwnRun(): void {
            const sheet = opened([]);
            const warning = findChild(sheet.contentItem, "deployRebootWarning");
            verify(!warning.visible);

            findChild(sheet.contentItem, "deployChange_alpha").clicked();
            findChild(sheet.contentItem, "deploy_reboot_alpha").toggle();
            findChild(sheet.contentItem, "deploy_reboot_alpha").toggled();

            verify(warning.visible);
            verify(warning.text.includes("Reboots after the deploy: alpha."), warning.text);
            compare(command(sheet), "colmena --color never apply --verbose --reboot --on alpha switch\ncolmena --color never apply --verbose --on beta switch");
            compare(findChild(sheet.contentItem, "deploySummary_alpha").text, "switch · built here · reboots");
        }

        function test_theRebootWarningEscapesNodeNames(): void {
            const sheet = opened(["<b>x</b>"]);
            findChild(sheet.contentItem, "deploy_reboot").toggle();
            findChild(sheet.contentItem, "deploy_reboot").toggled();

            const text = findChild(sheet.contentItem, "deployRebootWarning").text;
            verify(text.includes("&lt;b&gt;x&lt;/b&gt;"), text);
        }

        function test_aNodeOptionKeepsTheKeyboardFocus(): void {
            const sheet = opened([]);
            findChild(sheet.contentItem, "deployChange_alpha").clicked();
            const gzip = findChild(sheet.contentItem, "deploy_gzip_alpha");
            gzip.forceActiveFocus();

            keyClick(Qt.Key_Space);
            verify(command(sheet).includes("--on alpha switch\n"), command(sheet));
            verify(findChild(sheet.contentItem, "deployOwn_alpha").visible);
            verify(gzip.activeFocus, "the change moved the focus away");

            keyClick(Qt.Key_Space);
            verify(!findChild(sheet.contentItem, "deployOwn_alpha").visible);
            verify(gzip.checked);
        }

        // As colmena does for `--reboot` without a goal, a reboot moves a goal it would undo to boot.
        function test_aRebootTurnsATestIntoABootAndATestTurnsTheRebootOff(): void {
            const sheet = opened(["alpha"]);
            findChild(sheet.contentItem, "deployGoal").picked("test");
            const reboot = findChild(sheet.contentItem, "deploy_reboot");
            reboot.toggle();
            reboot.toggled();

            compare(findChild(sheet.contentItem, "deployGoal").currentValue, "boot");
            compare(command(sheet), "colmena --color never apply --verbose --reboot --on alpha boot");

            findChild(sheet.contentItem, "deployGoal").picked("dry_activate");

            verify(!reboot.checked, "the reboot stayed on for a dry activation");
            verify(!findChild(sheet.contentItem, "deployRebootWarning").visible);
            compare(command(sheet), "colmena --color never apply --verbose --on alpha dry-activate");
        }

        function test_aRememberedRebootShowsWhenTheSheetOpens(): void {
            fakeFleet.remembered = {
                beta: {
                    goal: "boot",
                    reboot: true
                }
            };
            const sheet = opened([]);

            verify(findChild(sheet.contentItem, "deployRebootWarning").visible);
            verify(findChild(sheet.contentItem, "deployOwn_beta").visible);
            compare(findChild(sheet.contentItem, "deploySummary_beta").text, "boot · built on the node · reboots");
        }

        name: "DeployGoals"
        when: windowShown
    }
}
