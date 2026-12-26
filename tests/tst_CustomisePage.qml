import QtQuick
import QtTest

import "../src/qml/pages"
import "../src/qml/pages/changes/drafts.js" as Drafts
import "../src/qml/pages/customise"

Item {
    id: root

    width: 900
    height: 700

    ListModel {
        id: fakeModel

        property FakeModel recorded: FakeModel {
            of: "CustomiseModel"
            fake: fakeModel
            helpers: ["emptyDraft", "calls", "refusal", "shownArgument", "note"]
        }
        property string attr: ""
        property string job: ""
        property string error: ""
        property string culprit: ""
        property bool checked: false
        property var rebuilds: null
        property var info: null
        property var draft: fakeModel.emptyDraft
        property bool changed: false
        property string unstaged: ""
        property var patch: null
        property var vanished: ({})
        property var versions: []
        property int recipe: 0
        property int revision: 0
        readonly property var emptyDraft: ({
                everywhere: false,
                arguments: 0,
                patches: [],
                extras: {},
                skipTests: false,
                source: null,
                dropped: [],
                empty: true,
                customised: false
            })
        property var calls: []
        property string refusal: ""
        property var shownArgument: null

        function note(call: var): void {
            fakeModel.calls = fakeModel.calls.concat([call]);
        }

        function open(attr: string, everywhere: bool, kept: string): void {
            fakeModel.attr = attr;
            fakeModel.unstaged = kept;
            fakeModel.note(["open", attr, everywhere]);
        }

        function close(): void {
            fakeModel.note(["close"]);
        }

        function search(query: string): void {
        }

        function set_show_all(all: bool): void {
            fakeModel.note(["all", all]);
        }

        function argument(name: string): var {
            return fakeModel.shownArgument;
        }

        function set_argument(name: string, kind: string, value: var): string {
            fakeModel.note(["set", name, kind, value]);
            return fakeModel.refusal;
        }

        function reset_argument(name: string): void {
            fakeModel.note(["reset", name]);
        }

        function set_everywhere(everywhere: bool): void {
            fakeModel.note(["everywhere", everywhere]);
        }

        function set_extra(name: string, lines: string): string {
            fakeModel.note(["extra", name, lines]);
            if (lines.includes("!"))
                return "not a <b>name</b>";
            // The real model gives new values after each change.
            fakeModel.info = Object.assign({}, fakeModel.info);
            return "";
        }

        function set_skip_tests(skip: bool): void {
            fakeModel.note(["tests", skip]);
        }

        function download_patch(url: string): void {
            fakeModel.note(["download", url]);
        }

        function take_patch(): void {
            fakeModel.note(["take"]);
            fakeModel.patch = null;
        }

        function drop_patch(): void {
            fakeModel.note(["drop"]);
            fakeModel.patch = null;
        }

        function remove_patch(name: string): void {
            fakeModel.note(["unpatch", name]);
        }

        function keep_patch(name: string, keep: bool): void {
            fakeModel.note(["keep", name, keep]);
        }

        function find_versions(): void {
            fakeModel.note(["versions"]);
        }

        function fetch_version(at: string): void {
            fakeModel.note(["fetch", at]);
        }

        function drop_version(): void {
            fakeModel.note(["drop version"]);
        }

        function caught_up(): var {
            return {};
        }

        function use_nixpkgs_version(attr: string): void {
        }

        function check(): void {
            fakeModel.note(["check"]);
        }

        function stage(): void {
            fakeModel.note(["stage"]);
        }

        function remove(): void {
            fakeModel.note(["remove"]);
        }

        function test_build(): void {
            fakeModel.note(["build"]);
        }

        function cancel(): void {
            fakeModel.note(["cancel"]);
        }

        function dismiss(): void {
            fakeModel.error = "";
        }
    }

    FakeApp {
        id: fakeApp

        customiseModel: fakeModel

        changeModel: FakeModel {
            property int revision: 0
            property var sources: []

            function package_state(attr: string): string {
                return "";
            }

            function package_states(attr: string): var {
                return like("package_states", []);
            }

            function setting(name: string, specialisation: string): var {
                return like("setting", {
                    state: ""
                });
            }

            function customised(attr: string): string {
                return "";
            }

            function specialisations(): var {
                return like("specialisations", []);
            }

            function source_list(): var {
                return like("source_list", sources);
            }

            of: "ChangeModel"
            helpers: ["sources"]
        }
        optionModel: FakeModel {
            readonly property int revision: 0

            function module_for(attr: string, prefix: string): string {
                return "";
            }

            of: "OptionModel"
        }
        pinsModel: FakePins {
        }
        setupModel: FakeModel {
            property var picked: null

            signal state_changed

            of: "SetupModel"
        }
        systemModel: FakeModel {
            property bool running: false
            property string kind: "nixos"
            property var capabilities: like("capabilities", {
                native: true
            })

            of: "SystemModel"
        }
        packageModel: FakeModel {
            readonly property int revision: 0
            readonly property var users: []
            property var top: (query, count) => ({
                        total: 1,
                        rows: [
                            {
                                attr: query,
                                version: "1",
                                description: "<b>any</b>",
                                installed: false
                            }
                        ]
                    })

            function details(attr: string): var {
                return like("details", {
                    state: "ready",
                    installed: false,
                    meta: {}
                });
            }

            function request_details(attr: string): void {
            }

            function problems(attr: string): var {
                return like("problems", []);
            }

            of: "PackageModel"
        }
    }

    Component {
        id: pageComponent

        PackageDetailsPage {
            app: fakeApp
            attr: "waybar"
            tab: "customise"
            width: root.width
            height: root.height
        }
    }

    Component {
        id: choiceComponent

        PackageChoice {
            packages: fakeApp.packageModel
            suggestions: [
                {
                    attr: "gtkmm3",
                    version: "3",
                    description: ""
                }
            ]
        }
    }

    SignalSpy {
        id: choiceSpy

        signalName: "picked"
    }

    TestCase {
        id: testCase

        property var page: null

        function row(name: string, more: var): var {
            return Object.assign({
                name: name,
                kind: "switch",
                guessed: false,
                note: "",
                current: "true",
                computed: false,
                changed: false,
                value: "",
                related: ""
            }, more);
        }

        function info(more: var): var {
            return Object.assign({
                version: "1.0",
                overlay: "works",
                unwrapped: "",
                extras: [
                    {
                        name: "mesonFlags",
                        packages: false
                    }
                ],
                tests: true,
                arguments: 2,
                others: 1,
                upstream: upstream({})
            }, more);
        }

        function upstream(more: var): var {
            return Object.assign({
                repo: "Alexays/Waybar",
                at: "0.12.0",
                refusal: null,
                patches: ["paths.patch"],
                slow: false,
                took: null
            }, more);
        }

        function sourcePart(): var {
            testCase.page.customising.picked = "source";
            tryVerify(() => findChild(testCase.page, "sourceChanges") !== null);
            return findChild(testCase.page, "sourceChanges");
        }

        function calls(name: string): var {
            return fakeModel.calls.filter(call => call[0] === name);
        }

        function action(name: string): var {
            return testCase.page.actions.find(action => action.objectName === name);
        }

        function init(): void {
            fakeModel.clear();
            fakeModel.append(row("withSystemd", {}));
            fakeModel.append(row("gtkmm3", {
                kind: "package",
                current: "gtkmm-3.24",
                related: "withSystemd",
                guessed: true
            }));
            fakeModel.info = info({});
            fakeModel.draft = fakeModel.emptyDraft;
            fakeModel.changed = false;
            fakeModel.unstaged = "";
            fakeApp.drafts.byTarget = {};
            fakeModel.calls = [];
            fakeModel.error = "";
            fakeModel.culprit = "";
            fakeModel.refusal = "";
            fakeModel.job = "";
            fakeModel.patch = null;
            fakeModel.versions = [];
            fakeModel.recipe = 0;
            fakeModel.checked = false;
            fakeModel.rebuilds = null;
            fakeApp.changeModel.sources = [];
            fakeApp.shown = [];
            testCase.page = createTemporaryObject(pageComponent, root);
            tryVerify(() => calls("open").length === 1);
        }

        function rowOf(name: string): var {
            const list = findChild(testCase.page, "packageDetails");
            for (let index = 0; index < list.count; index++) {
                const item = list.itemAtIndex(index);
                if (item?.name === name)
                    return item;
            }
            return null;
        }

        function test_a_switch_has_three_states(): void {
            tryVerify(() => rowOf("withSystemd") !== null);
            const picker = findChild(rowOf("withSystemd"), "argumentSwitch");
            compare(picker.currentValue, "");
            picker.choose("false");
            compare(calls("set")[0], ["set", "withSystemd", "switch", false]);

            fakeModel.setProperty(0, "changed", true);
            fakeModel.setProperty(0, "value", "false");
            compare(picker.currentValue, "false");
            picker.choose("");
            compare(calls("reset")[0], ["reset", "withSystemd"]);
        }

        function test_a_package_offers_what_could_fit(): void {
            fakeModel.shownArgument = {
                name: "gtkmm3",
                kind: "package",
                current: "gtkmm-3.24",
                computed: false,
                nullable: false,
                note: "",
                related: "withSystemd",
                choices: [],
                suggestions: [
                    {
                        attr: "gtkmm3",
                        version: "3.24",
                        description: "",
                        current: true,
                        other_project: false
                    },
                    {
                        attr: "gtkmm4",
                        version: "4.0",
                        description: "",
                        current: false,
                        other_project: false
                    }
                ],
                draft: null
            };
            tryVerify(() => rowOf("gtkmm3") !== null);
            verify(findChild(rowOf("gtkmm3"), "argumentGuess").visible);
            findChild(rowOf("gtkmm3"), "argumentEdit").clicked();
            const sheet = findChild(testCase.page, "argumentSheet");
            tryVerify(() => sheet.opened);
            verify(!findChild(sheet.contentItem, "argumentKind").options.some(option => option.value === "nothing"));
            verify(!sheet.complete);

            const choice = findChild(sheet.contentItem, "argumentPackages");
            compare(choice.shown.length, 2);
            choice.picked("gtkmm4");
            compare(sheet.input, "gtkmm4");
            choice.query = "hello";
            compare(choice.shown[0].attr, "hello");

            fakeModel.refusal = "no such package";
            sheet.use();
            verify(sheet.opened);
            compare(sheet.problem, "no such package");
            fakeModel.refusal = "";
            sheet.use();
            compare(calls("set")[1], ["set", "gtkmm3", "package", "gtkmm4"]);
            tryVerify(() => !sheet.opened);
        }

        function test_a_value_is_read_as_its_kind_data(): var {
            return [
                {
                    tag: "nothing",
                    kind: "package",
                    draft: "nothing",
                    picked: "nothing",
                    value: null
                },
                {
                    tag: "number",
                    kind: "number",
                    draft: {
                        number: 7
                    },
                    picked: "number",
                    value: 7
                },
                {
                    tag: "list",
                    kind: "list",
                    draft: {
                        texts: ["a b", "c"]
                    },
                    picked: "texts",
                    value: ["a b", "c"]
                },
                {
                    tag: "other",
                    kind: "other",
                    draft: {
                        expression: "x: x"
                    },
                    picked: "expression",
                    value: "x: x"
                }
            ];
        }

        function test_a_value_is_read_as_its_kind(data: var): void {
            fakeModel.shownArgument = {
                name: "x",
                kind: data.kind,
                nullable: true,
                draft: data.draft
            };
            const sheet = findChild(testCase.page, "argumentSheet");
            sheet.show("x");
            compare(sheet.kind, data.picked);
            sheet.use();
            compare(calls("set")[0], ["set", "x", data.picked, data.value]);
        }

        function test_typing_flags_keeps_the_field(): void {
            const field = extraField();
            const edit = findChild(field, "input");
            edit.forceActiveFocus();
            keyClick(Qt.Key_A);
            keyClick(Qt.Key_B);
            compare(calls("extra").map(call => call[2]), ["a", "ab"]);
            compare(findChild(testCase.page, "extra-mesonFlags"), field);
        }

        function extraField(): var {
            testCase.page.customising.picked = "build";
            tryVerify(() => findChild(testCase.page, "extra-mesonFlags") !== null);
            return findChild(testCase.page, "extra-mesonFlags");
        }

        function draftWith(flags: string): var {
            return Object.assign({}, fakeModel.emptyDraft, {
                extras: {
                    mesonFlags: flags
                },
                empty: false,
                customised: true
            });
        }

        function test_the_fields_follow_the_model(): void {
            fakeModel.draft = draftWith("-DA=1");
            const field = extraField();
            compare(field.text, "-DA=1");
            findChild(field, "input").forceActiveFocus();
            fakeModel.draft = fakeModel.emptyDraft;
            tryCompare(field, "text", "");
            compare(calls("extra"), []);

            field.text = "-DB=2\n";
            fakeModel.draft = draftWith("-DB=2");
            wait(0);
            compare(field.text, "-DB=2\n");
        }

        function test_a_refused_line_blocks_the_package(): void {
            fakeModel.changed = true;
            fakeModel.draft = draftWith("-DA=1");
            const field = extraField();
            verify(action("customiseStage").enabled);
            field.text = "-DA=1\n!";
            field.textEdited(field.text);
            for (const name of ["customiseStage", "customiseCheck", "customiseTest"])
                verify(!action(name).enabled, name);
            verify(findChild(testCase.page, "extraProblem").text.includes("&lt;b&gt;"));

            testCase.page.customising.picked = "arguments";
            verify(!action("customiseStage").enabled);
            compare(extraField().text, "-DA=1\n!");

            const again = extraField();
            again.text = "-DA=1";
            again.textEdited(again.text);
            verify(action("customiseStage").enabled);
            verify(!findChild(testCase.page, "extraProblem").visible);
        }

        function test_changes_that_are_not_staged_are_kept(): void {
            fakeModel.unstaged = "{\"skip_tests\":true}";
            const draft = fakeApp.drafts.all[0];
            compare(Drafts.label(draft), "waybar (customised package)");
            fakeModel.attr = "other";
            fakeModel.unstaged = "";
            verify(fakeApp.drafts.customised("waybar"));

            Drafts.open(fakeApp, draft);
            compare(fakeApp.shownOf("customise"), ["waybar"]);
            testCase.page.attr = "other";
            testCase.page.attr = "waybar";
            fakeModel.attr = "";
            testCase.page.customising.opened = "";
            testCase.page.customising.follow();
            compare(fakeModel.unstaged, "{\"skip_tests\":true}");
            fakeModel.unstaged = "";
            compare(fakeApp.drafts.all, []);
        }

        function shownTabs(): var {
            return findChild(testCase.page, "packageTabs");
        }

        function test_another_tab_keeps_what_was_read(): void {
            shownTabs().picked("about");
            verify(!findChild(testCase.page, "customiseTabs").visible);
            verify(!action("customiseStage").visible);
            wait(0);
            shownTabs().picked("customise");
            verify(findChild(testCase.page, "customiseTabs").visible);
            verify(action("customiseStage").visible);
            compare(calls("open").length, 1);
            compare(calls("close").length, 0);
        }

        function test_another_package_is_read_only_in_its_tab(): void {
            testCase.page.tab = "about";
            testCase.page.attr = "zlib";
            tryVerify(() => calls("close").length === 1);
            compare(calls("open").length, 1);
            testCase.page.tab = "customise";
            tryVerify(() => calls("open").length === 2);
            compare(calls("open")[1], ["open", "zlib", false]);
        }

        function test_a_package_that_cannot_be_customised_says_why(): void {
            const reason = findChild(testCase.page, "customiseRefusal");
            verify(!reason.visible);
            testCase.page.specialisation = "gaming";
            verify(reason.visible && reason.text.includes("whole system"));
            verify(!findChild(testCase.page, "customiseTabs").visible);
            verify(!action("customiseStage").visible);

            testCase.page.specialisation = "";
            verify(!reason.visible);
            fakeApp.changeModel.sources = [
                {
                    label: "<b>unstable",
                    packages: [
                        {
                            name: "waybar",
                            note: ""
                        }
                    ],
                    modules: []
                }
            ];
            fakeApp.changeModel.revision++;
            verify(reason.visible && reason.text.includes("&lt;b&gt;unstable"));
        }

        function test_the_build_starts_at_its_top(): void {
            fakeModel.remove(1);
            testCase.page.height = 450;
            fakeModel.checked = true;
            tryVerify(() => rowOf("withSystemd") !== null);
            waitForRendering(testCase.page);
            testCase.page.customising.picked = "build";
            const list = findChild(testCase.page, "packageDetails");
            tryVerify(() => list.headerItem !== null);
            wait(50);
            compare(list.contentY, list.originY);
        }

        function test_a_replacement_is_picked_by_keyboard(): void {
            const choice = createTemporaryObject(choiceComponent, root);
            const entry = findChild(choice, "packageChoice");
            entry.forceActiveFocus(Qt.TabFocusReason);
            verify(entry.focusPolicy & Qt.TabFocus);
            choiceSpy.target = choice;
            keyClick(Qt.Key_Return);
            compare(choiceSpy.count, 1);
        }

        function test_a_downloaded_patch_is_shown_first(): void {
            testCase.page.customising.picked = "build";
            tryVerify(() => findChild(testCase.page, "patchUrl") !== null);
            findChild(testCase.page, "patchUrl").text = "https://example.org/a.patch";
            findChild(testCase.page, "patchDownload").clicked();
            compare(calls("download").length, 1);

            fakeModel.patch = {
                name: "a.patch",
                text: "--- a\n+++ b\n",
                pull: null
            };
            const sheet = findChild(testCase.page, "patchSheet");
            tryVerify(() => sheet.opened);
            verify(findChild(sheet.contentItem, "patchStranger").visible);
            compare(calls("take").length, 0);
            sheet.close();
            tryCompare(fakeModel, "patch", null);
            compare(calls("drop").length, 1);
        }

        function test_a_wrapper_leads_to_its_program(): void {
            fakeModel.info = info({
                unwrapped: "mpv-unwrapped"
            });
            verify(findChild(testCase.page, "customiseWrapper").visible);
            findChild(testCase.page, "argumentShowAll").checked = true;
            testCase.page.customising.openUnwrapped();
            tryVerify(() => calls("open").length === 2);
            compare(calls("open")[1], ["open", "mpv-unwrapped", true]);
            verify(!findChild(testCase.page, "argumentShowAll").checked);
        }

        function test_a_package_without_arguments_shows_its_build(): void {
            fakeModel.info = info({
                arguments: 0,
                others: 0
            });
            const tabs = findChild(testCase.page, "customiseTabs");
            compare(tabs.views.map(view => view.name).filter(name => !tabs.hidden.includes(name)), ["build", "source"]);
            tryVerify(() => findChild(testCase.page, "skipTests") !== null);
            const placeholder = findChild(testCase.page, "customisePlaceholder");
            verify(!placeholder.visible);
        }

        function test_a_package_of_a_set_has_one_scope(): void {
            fakeModel.info = info({
                overlay: "part-of-set"
            });
            verify(!findChild(testCase.page, "customiseScope").enabled);
            verify(findChild(testCase.page, "customiseScopeNote").visible);
        }

        function test_a_version_is_found_and_downloaded(): void {
            const part = sourcePart();
            verify(findChild(part, "sourcePresent").text.includes("github.com/Alexays/Waybar"));
            findChild(part, "sourceFind").clicked();
            compare(calls("versions").length, 1);

            fakeModel.versions = [
                {
                    tag: "0.13.0",
                    version: "0.13.0"
                },
                {
                    tag: "0.12.0",
                    version: "0.12.0"
                }
            ];
            verify(!findChild(part, "sourceFind").visible);
            const picker = findChild(part, "sourceVersions");
            compare(picker.options[1].hint, "The version of nixpkgs");
            picker.choose("0.13.0");
            findChild(part, "sourceDownload").clicked();
            compare(calls("fetch"), [["fetch", "0.13.0"]]);

            verify(!findChild(part, "sourceBack").visible);
            fakeModel.draft = Object.assign({}, fakeModel.emptyDraft, {
                empty: false,
                source: {
                    version: "0.13.0",
                    repo: "Alexays/Waybar",
                    at: "0.13.0",
                    commit: false,
                    address: "https://github.com/a.tar.gz",
                    hash: "sha256-AAAA",
                    bytes: null
                }
            });
            const chosen = findChild(part, "sourceChosen");
            verify(chosen.visible && chosen.text.includes("sha256-AAAA"));
            verify(!chosen.text.includes("Size"));
            findChild(part, "sourceBack").clicked();
            compare(calls("drop version").length, 1);
        }

        function test_a_refused_source_names_the_reason_data(): var {
            return [
                {
                    tag: "second-hash",
                    refusal: {
                        kind: "second-hash",
                        attribute: "cargoDeps"
                    },
                    text: "cargoDeps"
                },
                {
                    tag: "not-github",
                    refusal: {
                        kind: "not-github"
                    },
                    text: "GitHub"
                },
                {
                    tag: "special",
                    refusal: {
                        kind: "special"
                    },
                    text: "submodules"
                }
            ];
        }

        function test_a_refused_source_names_the_reason(data: var): void {
            fakeModel.info = info({
                upstream: upstream({
                    refusal: data.refusal
                })
            });
            const part = sourcePart();
            verify(findChild(part, "sourceRefusal").visible);
            verify(findChild(part, "sourceRefusal").text.includes(data.text));
            verify(!findChild(part, "sourceVersion").visible);
            verify(findChild(part, "sourceChannel").visible);
        }

        function test_a_patch_of_nixpkgs_is_switched_off(): void {
            const kept = findChild(sourcePart(), "nixpkgsPatch");
            verify(kept.checked);
            kept.toggle();
            kept.toggled();
            compare(calls("keep"), [["keep", "paths.patch", false]]);

            fakeModel.draft = Object.assign({}, fakeModel.emptyDraft, {
                dropped: ["gone.patch"]
            });
            compare(sourcePart().patches, ["paths.patch", "gone.patch"]);
        }

        function test_a_pull_request_shows_whose_it_is(): void {
            extraField();
            fakeModel.patch = {
                name: "tool-7.patch",
                text: "+++ b\n",
                pull: {
                    repo: "other/Waybar",
                    number: 7,
                    title: "Fix <b>it</b>",
                    state: "merged",
                    foreign: true
                }
            };
            const sheet = findChild(testCase.page, "patchSheet");
            tryVerify(() => sheet.opened);
            compare(findChild(sheet.contentItem, "patchPull").text, "Merged pull request other/Waybar #7: Fix <b>it</b>");
            compare(findChild(sheet.contentItem, "patchPull").textFormat, Text.PlainText);
            verify(findChild(sheet.contentItem, "patchForeign").visible);
            sheet.close();
        }

        function test_a_pull_request_of_nixpkgs_leads_to_its_package(): void {
            const action = findChild(testCase.page, "customiseError").actions[0];
            verify(!action.visible);
            fakeModel.error = "no patch";
            fakeModel.recipe = 42;
            verify(action.visible);
            action.trigger();
            const sheet = testCase.page.pinSheet;
            tryVerify(() => sheet.opened);
            compare([sheet.source, sheet.attr], ["pull:42", "waybar"]);
            sheet.close();
        }

        function test_a_long_build_is_announced(): void {
            const time = findChild(testCase.page, "customiseBuildTime");
            fakeModel.info = info({
                upstream: upstream({
                    slow: true
                })
            });
            verify(!time.visible);
            fakeModel.draft = Object.assign({}, fakeModel.emptyDraft, {
                empty: false
            });
            verify(time.visible && time.text.includes("hours"));
            fakeModel.info = info({
                upstream: upstream({
                    slow: true,
                    took: 120
                })
            });
            verify(time.text.includes("2 min"));
        }

        function test_a_home_changes_only_the_package(): void {
            fakeModel.info = info({
                overlay: "home",
                unwrapped: "mpv-unwrapped"
            });
            verify(!findChild(testCase.page, "customiseScope").enabled);
            verify(findChild(testCase.page, "customiseScopeNote").visible);
            verify(!findChild(testCase.page, "customiseWrapper").actions[0].visible);
        }

        function test_the_error_names_its_argument(): void {
            fakeModel.culprit = "gtkmm3";
            fakeModel.error = "attribute missing";
            compare(findChild(testCase.page, "customiseError").problem, "gtkmm3: attribute missing");
        }

        function test_actions_follow_the_state(): void {
            verify(!action("customiseStage").enabled);
            verify(!action("customiseTest").enabled);
            fakeModel.changed = true;
            fakeModel.draft = Object.assign({}, fakeModel.emptyDraft, {
                empty: false,
                customised: true
            });
            action("customiseStage").trigger();
            action("customiseTest").trigger();
            compare(calls("stage").length, 1);
            compare(calls("build").length, 1);
            verify(findChild(testCase.page, "customiseTesting").visible);

            fakeModel.checked = true;
            fakeModel.rebuilds = {
                packages: 126,
                rebuilt: 12
            };
            verify(findChild(testCase.page, "customiseChecked").text.includes("12 of 126"));

            fakeModel.job = "check";
            verify(!action("customiseStage").enabled);
            action("customiseCheck").trigger();
            compare(calls("cancel").length, 1);
        }

        name: "CustomisePage"
        when: windowShown
    }
}
