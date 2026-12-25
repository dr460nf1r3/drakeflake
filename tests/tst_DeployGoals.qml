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

            fakeFleet.answer({
                keysOnly: true,
                keysOnlyNodes: ["alpha"]
            });
            findChild(sheet.contentItem, "deployGoal").picked("upload_keys");

            compare(command(sheet), "colmena --color never apply --verbose --on alpha upload-keys");
            verify(!keys.enabled, "keys only can still turn off the keys");
            compare(findChild(sheet.contentItem, "deploySummary_alpha").text, "upload keys");
        }

        function test_oneNodeUploadsOnlyItsKeys(): void {
            const sheet = opened([]);
            findChild(sheet.contentItem, "deployChange_beta").clicked();
            fakeFleet.answer({
                keysOnlyNodes: ["beta"]
            });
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

            fakeFleet.answer({
                rebooting: ["alpha"]
            });
            findChild(sheet.contentItem, "deployChange_alpha").clicked();
            findChild(sheet.contentItem, "deploy_reboot_alpha").toggle();
            findChild(sheet.contentItem, "deploy_reboot_alpha").toggled();

            verify(warning.visible);
            verify(warning.text.includes("Reboots after the deploy: alpha."), warning.text);
            compare(command(sheet), "colmena --color never apply --verbose --reboot --on alpha switch\ncolmena --color never apply --verbose --on beta switch");
            compare(findChild(sheet.contentItem, "deploySummary_alpha").text, "switch · built here · reboots");
        }

        function test_theRebootWarningEscapesNodeNames(): void {
            fakeFleet.answer({
                rebooting: ["<b>x</b>"]
            });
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

        function test_theFormTakesWhatTheModelChangesWithAChoice(): void {
            const sheet = opened(["alpha"]);
            findChild(sheet.contentItem, "deployGoal").picked("test");
            const reboot = findChild(sheet.contentItem, "deploy_reboot");

            fakeFleet.answer({
                implied: {
                    goal: "boot"
                }
            });
            reboot.toggle();
            reboot.toggled();

            compare(findChild(sheet.contentItem, "deployGoal").currentValue, "boot");
            compare(command(sheet), "colmena --color never apply --verbose --reboot --on alpha boot");

            fakeFleet.answer({
                implied: {
                    reboot: false
                }
            });
            findChild(sheet.contentItem, "deployGoal").picked("dry_activate");

            verify(!reboot.checked, "the reboot stayed on for a dry activation");
            verify(!findChild(sheet.contentItem, "deployRebootWarning").visible);
            compare(command(sheet), "colmena --color never apply --verbose --on alpha dry-activate");
        }

        function test_aNodeTakesWhatTheModelChangesWithAChoice(): void {
            const sheet = opened([]);
            findChild(sheet.contentItem, "deployGoal_alpha").picked("test");

            fakeFleet.answer({
                implied: {
                    goal: "boot"
                }
            });
            findChild(sheet.contentItem, "deploy_reboot_alpha").toggle();
            findChild(sheet.contentItem, "deploy_reboot_alpha").toggled();

            compare(sheet.nodeOptions, {
                alpha: {
                    goal: "boot",
                    reboot: true
                }
            });
        }

        function test_aRememberedRebootShowsWhenTheSheetOpens(): void {
            fakeFleet.answer({
                rebooting: ["beta"]
            });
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
