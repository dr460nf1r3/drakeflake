import QtQuick
import QtTest

import "../src/qml/pages/packages"

Item {
    id: root

    width: 800
    height: 400

    QtObject {
        id: fakePage

        property string attr: "steam"
        property string specialisation: ""
        property string pkgState: ""
        property string stageError: ""
        readonly property var app: fakeApp
        readonly property var changes: fakeChanges
        readonly property var packages: ({
                revision: 0,
                problems: () => []
            })
    }

    FakeModel {
        id: fakeChanges

        property int revision: 0
        property var staged: ({})
        property var calls: []
        property string refuses: ""

        function setting(name: string, specialisation: string): var {
            return fakeChanges.like("setting", fakeChanges.staged[name] ?? {
                state: "",
                input: ""
            });
        }

        function stage_setting(name: string, type: string, input: string, settings: var): string {
            fakeChanges.calls.push([name, type, input, settings.specialisation]);
            return fakeChanges.refuses;
        }

        function stage_package_in(attr: string, add: bool, place: string): string {
            fakeChanges.calls.push([attr, add, place]);
            return "";
        }

        of: "ChangeModel"
        helpers: ["staged", "calls", "refuses"]
    }

    FakeApp {
        id: fakeApp

        systemModel: FakeModel {
            property string home_user: "alice"
            property var home_users: like("home_users", ["alice", "bob"])

            function select_home_user(user: string): void {
            }

            of: "SystemModel"
        }
        optionModel: FakeOptions {
            modules: ({
                    steam: "programs.steam.enable"
                })
        }
        homeModel: FakeOptions {
            modules: ({
                    "home-manager.users.alice.git": "home-manager.users.alice.programs.git.enable"
                })
        }
    }

    Component {
        id: hintComponent

        ModuleHint {
            width: root.width
            details: fakePage
        }
    }

    Component {
        id: adviceComponent

        PackageAdvice {
            width: root.width
            details: fakePage
        }
    }

    TestCase {
        function test_the_advice_comes_back_for_the_next_package(): void {
            fakePage.attr = "hello";
            const advice = createTemporaryObject(adviceComponent, root);
            verify(!advice.visible);

            fakePage.attr = "steam";
            verify(advice.visible);
        }

        function init(): void {
            fakePage.attr = "steam";
            fakePage.specialisation = "";
            fakePage.pkgState = "";
            fakePage.stageError = "";
            fakeChanges.staged = {};
            fakeChanges.calls = [];
            fakeChanges.refuses = "";
            fakeApp.optionModel.value = "";
            fakeApp.shown = [];
        }

        function test_theModuleReplacesAStagedPackage(): void {
            fakePage.pkgState = "add";
            fakePage.specialisation = "gaming";
            const hint = createTemporaryObject(hintComponent, root);
            verify(hint.visible);
            verify(hint.text.includes("programs.steam"));
            verify(hint.text.includes("&lt;b&gt;") && !hint.text.includes("More"));
            compare(fakeChanges.calls, []);
            hint.actions[1].trigger();
            compare(fakeChanges.calls, [["programs.steam.enable", "boolean", "true", "gaming"], ["steam", false, "gaming"]]);
        }

        function test_aRefusedOptionKeepsThePackage(): void {
            fakePage.pkgState = "add";
            fakeChanges.refuses = "no";
            const hint = createTemporaryObject(hintComponent, root);
            hint.actions[1].trigger();
            compare(fakePage.stageError, "no");
            compare(fakeChanges.calls.length, 1);
        }

        function test_anotherUserGetsTheirOwnOption(): void {
            fakePage.attr = "git";
            fakePage.specialisation = "home:bob";
            const hint = createTemporaryObject(hintComponent, root);
            hint.actions[1].trigger();
            compare(fakeChanges.calls, [["home-manager.users.bob.programs.git.enable", "boolean", "true", ""]]);
            hint.actions[0].trigger();
            compare(fakeApp.shown, [["option", "home-manager.users.bob.programs.git.enable", "homeModel"]]);
        }

        function test_aModuleInUseIsNotOfferedAgain(): void {
            fakeApp.optionModel.value = "true";
            const hint = createTemporaryObject(hintComponent, root);
            verify(hint.visible && !hint.actions[1].visible);

            fakeChanges.staged = {
                "programs.steam.enable": {
                    state: "set",
                    input: "false"
                }
            };
            fakeChanges.revision += 1;
            verify(hint.actions[1].visible);
        }

        function test_withoutAModuleThereIsNoHint(): void {
            fakePage.attr = "hello";
            verify(!createTemporaryObject(hintComponent, root).visible);
        }

        name: "ModuleHint"
        when: windowShown
    }

    component FakeOptions: FakeModel {
        id: options

        required property var modules
        property string value: ""
        readonly property int revision: 0

        function module_for(attr: string, prefix: string): string {
            return options.modules[prefix + attr] ?? "";
        }

        function details(name: string): var {
            return options.like("details", {
                type: "boolean",
                valueDisplay: options.value,
                description: "Whether to enable <b>{option}`x`.\nMore"
            });
        }

        of: "OptionModel"
        helpers: ["modules", "value"]
    }
}
