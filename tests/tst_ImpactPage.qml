import QtQuick
import QtTest

import "../src/qml/pages/changes"
import "../src/qml/pages/changes/impact.js" as Impact

Item {
    id: root

    function report(): var {
        return {
            same: false,
            findings: [
                {
                    kind: "boot_full",
                    need: 2048,
                    free: 1024
                },
                {
                    kind: "missing_source",
                    container: "web",
                    path: "/srv/<b>"
                }
            ],
            firewall: {
                state: "ports",
                opened: ["22/tcp"],
                closed: []
            },
            removed_users: ["bob"],
            session: ["display-manager.service"],
            units: {
                state: "changes",
                stop: [],
                restart: ["display-manager.service", "nginx.service"],
                reload: [],
                start: [],
                kept: [],
                connection: [],
                containers: []
            },
            packages: [
                {
                    name: "git",
                    old: ["2.1"],
                    new: ["2.2"],
                    old_size: 1000,
                    new_size: 3000
                }
            ],
            old_size: 1000,
            new_size: 3000
        };
    }

    function stateOf(state: string): var {
        return {
            available: true,
            saves_first: false,
            state: state,
            step: "",
            old: false,
            report: null
        };
    }

    width: 800
    height: 900

    FakeApp {
        id: fakeApp

        property var calls: []

        function startApply(mode: string): void {
            fakeApp.calls.push("apply " + mode);
        }

        changeModel: FakeModel {
            property var impact: root.stateOf("none")
            property bool ready: true
            property int count: 1
            property int checks_pending: 0
            property int checks_failed: 0

            function check_impact(): string {
                fakeApp.calls.push("check");
                return "";
            }

            of: "ChangeModel"
        }
        systemModel: FakeModel {
            property bool running: false
            property bool target_ready: true
            property var capabilities: like("capabilities", {
                apply: ["save", "build", "guard", "switch"]
            })

            function rebuild(mode: string): string {
                fakeApp.calls.push("rebuild " + mode);
                return "busy";
            }

            function cancel(): void {
                fakeApp.calls.push("cancel");
            }

            of: "SystemModel"
        }
    }

    Component {
        id: pageComponent

        ImpactPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    Component {
        id: actionComponent

        ImpactAction {
            app: fakeApp
        }
    }

    TestCase {
        id: testCase

        function open(impact: var): var {
            fakeApp.changeModel.impact = impact;
            return createTemporaryObject(pageComponent, root);
        }

        function compared(): var {
            const impact = root.stateOf("compared");
            impact.report = {
                impact: root.report(),
                settings: [
                    {
                        name: "services.nginx.enable",
                        before: "false",
                        after: "true",
                        same: false
                    },
                    {
                        name: "a.b",
                        before: "1",
                        after: "1",
                        same: true
                    }
                ]
            };
            return impact;
        }

        function action(page: var, name: string): var {
            return page.actions.find(action => action.objectName === name);
        }

        function init(): void {
            fakeApp.calls = [];
            fakeApp.changeModel.count = 1;
            fakeApp.systemModel.running = false;
        }

        function test_an_opened_page_checks_unless_its_result_still_fits(): void {
            open(root.stateOf("none"));
            compare(fakeApp.calls, ["check"]);

            open(compared());
            compare(fakeApp.calls, ["check"]);

            const old = compared();
            old.old = true;
            const page = open(old);
            compare(fakeApp.calls, ["check", "check"]);
            verify(findChild(page, "impactOld").visible);
        }

        function test_problems_come_first(): void {
            const lines = Impact.problems(root.report());
            compare(lines.length, 5);
            verify(lines[0].text.includes("/boot"));
            verify(lines[1].text.includes("/srv/<b>"));
            verify(lines[2].text.includes("graphical session"));
            verify(lines[3].text.includes("22/tcp"));
            verify(lines[4].text.includes("bob"));

            const page = open(compared());
            compare(findChild(page, "impactProblem").text, lines[0].text);
            verify(!findChild(page, "impactNoProblem").visible);
            verify(findChild(page, "impactUnits").text.includes("nginx.service"));
            verify(findChild(page, "impactPackage").to.startsWith("2.1 → 2.2, +"));
            verify(findChild(page, "impactWhy").visible);
            compare(findChild(page, "impactWhy").text, "Why is it here?");
        }

        function test_a_long_list_of_packages_is_cut(): void {
            const impact = compared();
            const first = impact.report.impact.packages[0];
            impact.report.impact.packages = Array.from({
                length: 130
            }, (none, index) => Object.assign({}, first, {
                    name: "p" + index
                }));
            const page = open(impact);
            const rows = () => findChild(page, "impactAllPackages").parent.children.filter(child => child.objectName === "impactPackage").length;
            compare(rows(), 100);
            const all = findChild(page, "impactAllPackages");
            compare(all.text, "Show All (130)");
            all.clicked();
            compare(rows(), 130);
        }

        function test_a_setting_says_whether_it_has_an_effect(): void {
            const setting = findChild(open(compared()), "impactSetting");
            compare(setting.to, "false → true");
            verify(Impact.settingText(compared().report.settings[1]).startsWith("Stays 1."));
            compare(Impact.settingText({
                name: "a",
                before: null,
                after: "1",
                same: false
            }), "1");
            compare(Impact.settingText({
                name: "a",
                before: "50%2",
                after: "x",
                same: false
            }), "50%2 → x");
        }

        function test_versions_of_a_package_data(): var {
            return [
                {
                    tag: "new",
                    old: [],
                    now: ["1"],
                    text: "1, new, +"
                },
                {
                    tag: "removed",
                    old: ["1"],
                    now: [],
                    text: "1, removed, "
                },
                {
                    tag: "without a version",
                    old: [""],
                    now: ["1"],
                    text: "no version → 1, +"
                }
            ];
        }

        function test_versions_of_a_package(data: var): void {
            const text = Impact.packageText({
                name: "git",
                old: data.old,
                new: data.now,
                old_size: 0,
                new_size: 0
            });
            verify(text.startsWith(data.text), text);
        }

        function test_apply_saves_staged_changes_and_rebuilds_without_any(): void {
            const page = open(compared());
            action(page, "impactGuard").trigger();
            compare(fakeApp.calls, ["apply guard"]);

            fakeApp.changeModel.count = 0;
            action(page, "impactApply").trigger();
            compare(fakeApp.calls, ["apply guard", "rebuild switch"]);
            compare(findChild(page, "impactRefused").problem, "busy");
        }

        function test_a_failed_check_offers_no_apply(): void {
            const page = open(root.stateOf("failed"));
            verify(!action(page, "impactApply").visible);
            verify(findChild(page, "impactStopped").visible);

            const full = root.stateOf("no-room");
            full.report = {
                need: 2048,
                free: 1024
            };
            fakeApp.changeModel.impact = full;
            verify(findChild(page, "impactStopped").text.includes("/nix"));
        }

        function test_a_running_check_can_be_cancelled(): void {
            const impact = root.stateOf("running");
            impact.step = "build";
            const page = open(impact);
            compare(fakeApp.calls, []);
            verify(findChild(page, "impactLoading").visible);
            verify(!action(page, "impactAgain").visible);
            action(page, "impactCancel").trigger();
            compare(fakeApp.calls, ["cancel"]);
        }

        function test_the_action_says_when_it_saves(): void {
            fakeApp.changeModel.impact = root.stateOf("none");
            const button = createTemporaryObject(actionComponent, root);
            compare(button.text, "Check Impact…");
            verify(button.enabled);

            const saves = root.stateOf("none");
            saves.saves_first = true;
            fakeApp.changeModel.impact = saves;
            compare(button.text, "Save and Check Impact…");

            const other = root.stateOf("none");
            other.available = false;
            fakeApp.changeModel.impact = other;
            verify(!button.visible);

            fakeApp.systemModel.running = true;
            verify(!button.enabled);
        }

        name: "ImpactPage"
        when: windowShown
    }
}
