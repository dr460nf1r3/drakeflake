import QtQuick
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/pages/packages"

Item {
    id: root

    property var calls: []

    function applicationWindow(): var {
        return {
            overlay: root
        };
    }

    function problem(kind: string, attr: string, more: var): var {
        return Object.assign({
            attr: attr,
            kind: kind,
            name: attr,
            vulnerabilities: [],
            mergeable: true,
            every: true,
            byHand: null
        }, more);
    }

    width: 800
    height: 600

    FakeModel {
        id: fakePackages

        property int revision: 0
        property var open: []

        function problems(attr: string): var {
            return fakePackages.like("problems", fakePackages.open.filter(problem => attr === "" || problem.attr === attr));
        }

        function show(open: var): void {
            fakePackages.open = open;
            fakePackages.revision += 1;
        }

        of: "PackageModel"
        helpers: ["open", "show"]
    }

    FakeModel {
        id: fakeChanges

        readonly property int revision: 0

        function stage_unfree(name: string, mergeable: bool): void {
            root.calls.push(["unfree", name, mergeable]);
        }

        function stage_insecure(name: string): void {
            root.calls.push(["insecure", name]);
        }

        of: "ChangeModel"
    }

    Component {
        id: noticeComponent

        PolicyNotice {
            width: root.width
            packages: fakePackages
            changes: fakeChanges
        }
    }

    TestCase {
        function init(): void {
            root.calls = [];
            fakePackages.show([]);
        }

        function openDialog(open: var): var {
            fakePackages.show(open);
            const notice = createTemporaryObject(noticeComponent, root);
            notice.actions[0].trigger();
            tryVerify(() => notice.dialog.opened);
            return notice.dialog;
        }

        function test_nothingToAllowShowsNothing(): void {
            const notice = createTemporaryObject(noticeComponent, root);
            verify(!notice.visible);
            compare(notice.problem, null);
        }

        function test_onlyThePackageIsAllowedUnlessTheUserAsksForAll(): void {
            const dialog = openDialog([root.problem("unfree", "steam", {
                    mergeable: false
                })]);
            const choice = findChild(dialog.contentItem, "policyChoice");
            verify(choice.visible);
            compare(choice.currentLabel, qsTr("Only %1 (recommended)").arg("steam"));
            compare(root.calls, []);
            dialog.stage();
            compare(root.calls, [["unfree", "steam", false]]);

            dialog.show(root.problem("unfree", "steam", {}));
            choice.picked(true);
            dialog.stage();
            compare(root.calls[1], ["unfree", "*", true]);

            dialog.show(root.problem("unfree", "steam", {}));
            verify(!dialog.every);
        }

        function test_allUnfreePackagesAreNotOfferedAgainstTheUser(): void {
            const dialog = openDialog([root.problem("unfree", "steam", {
                    every: false
                })]);
            verify(!findChild(dialog.contentItem, "policyChoice").visible);
        }

        function test_anInsecurePackageShowsItsProblemsPlain(): void {
            const dialog = openDialog([root.problem("insecure", "olm", {
                    name: "olm-3.2.16",
                    vulnerabilities: ["<b>CVE-1", "CVE-2"]
                })]);
            const list = findChild(dialog.contentItem, "policyVulnerabilities");
            compare(list.text, "• <b>CVE-1\n• CVE-2");
            compare(list.textFormat, Text.PlainText);
            verify(findChild(dialog.contentItem, "policyWarning").text.includes("olm-3.2.16"));
            verify(!findChild(dialog.contentItem, "policyChoice").visible);
            dialog.stage();
            compare(root.calls, [["insecure", "olm-3.2.16"]]);
        }

        function test_aSettingOfAnotherFileIsOnlyShown(): void {
            const dialog = openDialog([root.problem("insecure", "olm", {
                    byHand: {
                        cause: "defined",
                        files: ["hosts/alpha.nix"],
                        line: "\"olm-3.2.16\""
                    }
                })]);
            verify(findChild(dialog.contentItem, "policyByHand").text.startsWith("hosts/alpha.nix"));
            const line = findChild(dialog.contentItem, "policyLine");
            compare(line.text, "\"olm-3.2.16\"");
            tryVerify(() => line.width > 0 && line.height > 0);
            const shown = dialog.customFooterActions.filter(action => action.visible).map(action => action.text);
            compare(shown, [qsTr("Copy"), qsTr("Close")]);
        }

        function test_aBrokenPackageOnlyWarnsAndComesLast(): void {
            fakePackages.show([root.problem("broken", "gone", {}), root.problem("unfree", "steam", {})]);
            const notice = createTemporaryObject(noticeComponent, root);
            verify(notice.text.includes("steam"));
            notice.actions[1].trigger();
            verify(notice.text.includes("gone"));
            verify(!notice.actions[0].visible);
            notice.actions[1].trigger();
            verify(!notice.visible);
        }

        name: "PolicyNotice"
        when: windowShown
    }
}
