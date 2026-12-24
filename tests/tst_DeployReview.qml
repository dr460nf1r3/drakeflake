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

        function action(sheet: var, name: string): var {
            return sheet.customFooterActions.find(each => each.objectName === name);
        }

        function test_aReviewBuildsAndListsTheChangesOfEachNode(): void {
            const sheet = opened(["alpha", "beta"]);
            const list = findChild(sheet.contentItem, "deployReviewList");
            verify(!list.visible);

            action(sheet, "deployReview").trigger();

            compare(fakeFleet.reviews.length, 1);
            tryVerify(() => list.visible);
            compare(action(sheet, "deployReview").text, "Stop the Review");
            verify(!action(sheet, "deployConfirm").enabled, "a deploy can start while the review builds");

            fakeFleet.finishReview([
                {
                    name: "alpha",
                    result: "changes",
                    progress: "done",
                    lines: ["<b>nginx</b>: 1.26.2 → 1.27.3", "linux: 6.12.7 → 6.12.8"],
                    cut: true,
                    reason: "",
                    detail: ""
                },
                {
                    name: "beta",
                    result: "not_comparable",
                    progress: "done",
                    lines: [],
                    cut: false,
                    reason: "built_elsewhere",
                    detail: "nix: command not found"
                },
                {
                    name: "gamma",
                    result: "not_comparable",
                    progress: "done",
                    lines: [],
                    cut: false,
                    reason: "built_missing",
                    detail: ""
                }
            ]);

            const alpha = findChild(list, "deployReview_alpha");
            compare(findChild(alpha, "deployReviewResult").text, "alpha: 2 changes");
            compare(findChild(alpha, "deployReviewLines").text, "<b>nginx</b>: 1.26.2 → 1.27.3\nlinux: 6.12.7 → 6.12.8");
            verify(findChild(alpha, "deployReviewCut").visible);
            const beta = findChild(list, "deployReview_beta");
            verify(findChild(beta, "deployReviewResult").text.includes("the comparison on the node failed"));
            compare(findChild(beta, "deployReviewDetail").text, "nix: command not found");
            verify(findChild(findChild(list, "deployReview_gamma"), "deployReviewResult").text.includes("the built system is not in the store"));
            verify(!findChild(list, "deployReviewStale").visible);
            verify(action(sheet, "deployConfirm").enabled);
        }

        function test_theChecksOfANodeStandWithItsChanges(): void {
            const sheet = opened(["alpha"]);
            findChild(sheet.contentItem, "deployReviewUnits").checked = false;
            action(sheet, "deployReview").trigger();
            verify(!fakeFleet.askedUnits);

            fakeFleet.finishReview([
                {
                    name: "alpha",
                    result: "same",
                    progress: "done",
                    lines: [],
                    checks: {
                        findings: [
                            {
                                kind: "missing_source",
                                container: "web",
                                path: "/srv/<b>web</b>"
                            }
                        ],
                        units: {
                            state: "changes",
                            stop: [],
                            restart: ["nginx.service", "sshd.service"],
                            reload: [],
                            start: [],
                            kept: [],
                            containers: [],
                            connection: ["sshd.service"]
                        }
                    }
                }
            ]);

            const list = findChild(sheet.contentItem, "deployReview_alpha");
            const texts = [];
            for (const child of list.children)
                if (child.objectName === "deployReviewCheck")
                    texts.push(child.text);
            compare(texts, ["The container web mounts /srv/<b>web</b>, which does not exist on the node.", "Can cut your connection: sshd.service", "Restarts: nginx.service, sshd.service"]);
        }

        function test_aSmallChangeIsNotCalledNoChange(): void {
            const sheet = opened(["alpha"]);
            action(sheet, "deployReview").trigger();
            fakeFleet.finishReview([
                {
                    name: "alpha",
                    result: "small_changes",
                    lines: [],
                    checks: {
                        units: {
                            state: "other_failed"
                        }
                    }
                }
            ]);

            const alpha = findChild(sheet.contentItem, "deployReview_alpha");
            compare(findChild(alpha, "deployReviewResult").text, "alpha: the system changes, but no package version does");
            compare(findChild(alpha, "deployReviewCheck").text, "Units: not checked, because the dry activation of another node failed.");
        }

        // The model sends a new review with every message, also when only a node was checked.
        function test_anotherMessageKeepsTheListOfChanges(): void {
            const nodes = detail => [
                    {
                        name: "alpha",
                        result: "changes",
                        detail: detail,
                        lines: ["linux: 6.12.7 → 6.12.8"]
                    }
                ];
            const sheet = opened(["alpha"]);
            action(sheet, "deployReview").trigger();
            fakeFleet.finishReview(nodes(""));
            const before = findChild(sheet.contentItem, "deployReviewLines");

            fakeFleet.finishReview(nodes("changed"));

            compare(findChild(sheet.contentItem, "deployReviewLines"), before);
        }

        // The review belongs to the deploy it was made for, so a change of the plan marks it.
        function test_aChangedPlanMarksTheReviewAsStale(): void {
            const sheet = opened(["alpha"]);
            action(sheet, "deployReview").trigger();
            fakeFleet.finishReview([]);

            findChild(sheet.contentItem, "deployGoal").picked("boot");

            tryVerify(() => findChild(sheet.contentItem, "deployReviewStale").visible);
        }

        function test_closingTheSheetStopsARunningReview(): void {
            const sheet = opened(["alpha"]);
            action(sheet, "deployReview").trigger();

            sheet.close();

            compare(fakeFleet.cancels, 1);
        }

        function test_aRefusedReviewSaysWhy(): void {
            fakeFleet.refusal = "There is 1 unsaved change.";
            const sheet = opened(["alpha"]);

            action(sheet, "deployReview").trigger();

            compare(findChild(sheet.contentItem, "deployProblem").problem, "There is 1 unsaved change.");
            verify(!findChild(sheet.contentItem, "deployReviewList").visible);
        }

        name: "DeployReview"
        when: windowShown
    }
}
