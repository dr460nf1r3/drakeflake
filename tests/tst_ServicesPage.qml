import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/pages"
import "../src/qml/pages/services/states.js" as States

Item {
    id: root

    width: 800
    height: 700

    ListModel {
        id: fakeUnits

        property FakeModel recorded: FakeModel {
            of: "UnitsModel"
            fake: fakeUnits
            helpers: ["loads", "looks", "filters", "done", "logs", "add", "show"]
        }
        property bool loading: false
        property bool here: true
        property string error: ""
        property string definitions_error: ""
        property var opened: fakeUnits.recorded.like("opened", {})
        property var log: fakeUnits.recorded.like("log", {})
        property int loads: 0
        property int looks: 0
        property int logs: 0
        property var filters: []
        property var done: []

        function add(name: string, active: string): void {
            fakeUnits.append({
                key: "system:" + name,
                unit: name,
                description: "<b>" + name + "</b>",
                active: active,
                sub: active === "active" ? "running" : active,
                of_user: false,
                failing: active === "failed",
                fresh: false
            });
        }

        function show(values: var): void {
            fakeUnits.opened = fakeUnits.recorded.like("opened", Object.assign({
                key: "system:sshd.service",
                unit: "sshd.service",
                known: true
            }, values));
        }

        function load(): void {
            fakeUnits.loads++;
        }

        function look_again(): void {
            fakeUnits.looks++;
        }

        function filter(query: string, all: bool): void {
            fakeUnits.filters = [query, all];
        }

        function open(key: string): void {
            fakeUnits.show({
                key: key
            });
        }

        function close(): void {
            fakeUnits.opened = {};
        }

        function show_log(): void {
            fakeUnits.logs++;
        }

        function act(action: string): void {
            fakeUnits.done = fakeUnits.done.concat([action]);
        }
    }

    FakeModel {
        id: fakeSystem

        property bool target_ready: true
        property bool running: false
        property var home_users: []

        of: "SystemModel"
    }

    FakeModel {
        id: fakeOptions

        property var files: []

        function open_in_editor(file: string, line: int): void {
            fakeOptions.files = [file, line];
        }

        of: "OptionModel"
        helpers: ["files"]
    }

    FakeApp {
        id: fakeApp

        unitsModel: fakeUnits
        systemModel: fakeSystem
        optionModel: fakeOptions
    }

    ServicesPage {
        id: page

        app: fakeApp
        anchors.fill: parent
    }

    TestCase {
        function init(): void {
            page.visible = true;
            fakeUnits.clear();
            fakeUnits.opened = {};
            fakeUnits.log = {};
            fakeUnits.done = [];
            fakeUnits.here = true;
            fakeApp.shown = [];
            fakeUnits.add("sshd.service", "failed");
            fakeUnits.add("nscd.service", "active");
            tryCompare(list(), "count", 2);
        }

        function list(): var {
            return findChild(page, "unitList");
        }

        function row(index: int): var {
            tryVerify(() => list().itemAtIndex(index) !== null);
            return list().itemAtIndex(index);
        }

        function test_the_state_is_asked_only_while_the_page_shows(): void {
            const timer = findChild(page, "unitTimer");
            verify(timer.running);

            timer.interval = 20;
            fakeUnits.looks = 0;
            tryVerify(() => fakeUnits.looks > 1);

            page.visible = false;
            verify(!timer.running);
            const before = fakeUnits.looks;
            wait(100);
            compare(fakeUnits.looks, before);

            page.visible = true;
            verify(timer.running);
        }

        function test_another_host_is_not_asked(): void {
            fakeUnits.here = false;
            verify(!findChild(page, "unitTimer").running);
            verify(findChild(page, "unitsElsewhere").visible);
        }

        function test_a_run_ends_with_a_new_list(): void {
            fakeSystem.running = true;
            const before = fakeUnits.loads;
            fakeSystem.running = false;
            tryCompare(fakeUnits, "loads", before + 1);
        }

        function test_what_systemd_says_is_plain_text(): void {
            const description = findChild(row(0), "unitDescription");
            compare(description.text, "<b>sshd.service</b>");
            compare(description.textFormat, Text.PlainText);

            fakeUnits.show({});
            fakeUnits.log = fakeUnits.recorded.like("log", {
                state: "ready",
                text: "<img src='x'>",
                cut: false
            });
            tryVerify(() => findChild(row(0), "unitLogText") !== null);
            verify(findChild(row(0), "unitLogText").text.includes("<img src='x'>"));
        }

        function test_a_click_opens_and_closes(): void {
            row(0).clicked();
            compare(fakeUnits.opened.key, "system:sshd.service");
            verify(findChild(row(0), "unitShowLog").visible);
            findChild(row(0), "unitShowLog").clicked();
            compare(fakeUnits.logs > 0, true);
            row(0).clicked();
            compare(fakeUnits.opened.key, undefined);
        }

        function test_only_allowed_actions_are_offered(): void {
            fakeUnits.show({
                actions: ["restart"]
            });
            tryVerify(() => findChild(row(0), "unitAction_restart") !== null);
            compare(findChild(row(0), "unitAction_stop"), null);

            findChild(row(0), "unitAction_restart").clicked();
            compare(fakeUnits.done, ["restart"]);
            compare(fakeApp.section, "log");
        }

        function test_a_stop_asks_and_names_the_way_to_turn_it_off(): void {
            fakeUnits.show({
                actions: ["stop"]
            });
            page.request("stop");
            compare(fakeUnits.done, []);

            const dialog = page.actionDialog;
            tryVerify(() => dialog.opened);
            verify(dialog.subtitle.includes("change its option"));
            dialog.customFooterActions[0].trigger();
            compare(fakeUnits.done, ["stop"]);
            tryVerify(() => !dialog.opened);
        }

        function test_a_disruptive_restart_asks_and_says_so_before(): void {
            for (const [disruptive, text] of [[true, "Restart…"], [false, "Restart"]]) {
                fakeUnits.done = [];
                fakeUnits.show({
                    actions: ["restart"],
                    disruptive: disruptive
                });
                tryVerify(() => findChild(row(0), "unitAction_restart")?.text === text);
                findChild(row(0), "unitAction_restart").clicked();
                compare(fakeUnits.done, disruptive ? [] : ["restart"]);
                page.actionDialog.close();
                tryVerify(() => !page.actionDialog.visible);
            }
        }

        function test_an_error_is_not_shown_as_an_empty_search(): void {
            fakeUnits.clear();
            tryVerify(() => findChild(page, "unitsPlaceholder").visible);
            fakeUnits.error = "systemd does not answer";
            verify(!findChild(page, "unitsPlaceholder").visible);
            fakeUnits.error = "";
        }

        function test_a_log_without_access_names_the_group(): void {
            fakeUnits.show({});
            fakeUnits.log = fakeUnits.recorded.like("log", {
                state: "no_access"
            });
            tryVerify(() => findChild(row(0), "unitLogProblem") !== null);
            const problem = findChild(row(0), "unitLogProblem");
            verify(problem.visible);
            verify(problem.text.includes("systemd-journal"));
            compare(problem.textFormat, Text.PlainText);
        }

        function test_the_settings_open_their_option(): void {
            fakeUnits.show({
                origin: {
                    source: "configuration",
                    option: "systemd.services.sshd",
                    parent: "systemd.services",
                    package: "",
                    more: 0,
                    places: [
                        {
                            file: "/flake/a.nix",
                            line: 3,
                            display: "a.nix",
                            local: true
                        }
                    ],
                    settings: [
                        {
                            name: "services.openssh.enable",
                            on: true
                        }
                    ]
                }
            });
            tryVerify(() => findChild(row(0), "unitSetting") !== null);
            const link = findChild(row(0), "unitSetting");
            wait(300);
            findChild(row(0), "unitSetting").clicked(null);
            compare(fakeApp.shownOf("option"), ["services.openssh.enable"]);

            findChild(row(0), "unitPlace").clicked(null);
            compare(fakeOptions.files, ["/flake/a.nix", 3]);
            verify(findChild(row(0), "unitDefinition").visible);
        }

        function test_states_have_words(): void {
            compare(States.text({
                active: "activating",
                sub: "auto-restart"
            }), "Keeps crashing");
            compare(States.tone({
                active: "failed",
                sub: "failed"
            }), "negative");
            compare(States.reason("success"), "");
            verify(States.reason("new-result").includes("new-result"));
        }

        function test_the_filter_reaches_the_model(): void {
            const box = findChild(page, "allUnits") as Controls.CheckBox;
            box.click();
            compare(fakeUnits.filters, ["", true]);
            box.click();
            compare(fakeUnits.filters, ["", false]);
        }

        name: "ServicesPage"
        when: windowShown
    }
}
