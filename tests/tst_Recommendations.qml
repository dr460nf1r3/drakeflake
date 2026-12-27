import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/pages"
import "../src/qml/pages/actions/recommendations.js" as Recommendations

Item {
    id: root

    function applicationWindow(): var {
        return {
            overlay: root.Controls.Overlay.overlay
        };
    }

    width: 900
    height: 700

    FakeModel {
        id: fakeSystem

        property bool target_ready: true
        property bool running: false
        property string flake: "/flake"
        property string host: "alpha"
        property string kind: "nixos"
        property var hosts: []
        property var capabilities: fakeSystem.like("capabilities", {
            images: false,
            generations: true
        })

        of: "SystemModel"
    }

    FakeModel {
        id: fakeOptions

        property bool values_ready: true
        property int revision: 0
        property var asked: []
        property var requested: []
        property var shown: []

        signal state_changed

        function recommendation_options(): var {
            return fakeOptions.like("recommendation_options", ["a.known", "a.unknown", "a.touched"]);
        }

        function recommendations(generations: int, days: int, touched: var): var {
            fakeOptions.asked = [generations, days, touched];
            return fakeOptions.like("recommendations", fakeOptions.shown);
        }

        function hardware_options(signs: var): var {
            return fakeOptions.like("hardware_options", []);
        }

        function hardware_checks(signs: var, touched: var): var {
            return fakeOptions.like("hardware_checks", []);
        }

        function details(name: string): var {
            return fakeOptions.like("details", {
                type: "boolean",
                valueState: name === "a.unknown" && !fakeOptions.requested.includes(name) ? "unknown" : "ready"
            });
        }

        function request_value(name: string): void {
            fakeOptions.requested.push(name);
        }

        of: "OptionModel"
        helpers: ["asked", "requested", "shown"]
    }

    FakeModel {
        id: fakeChanges

        property int revision: 0
        property var staged: []

        function option_state(name: string): string {
            return name.startsWith("a.touched") ? "reset" : "";
        }

        function stage_option(name: string, type: string, input: string): string {
            fakeChanges.staged.push([name, type, input]);
            return "";
        }

        of: "ChangeModel"
        helpers: ["staged"]
    }

    FakeApp {
        id: fakeApp

        section: "actions"
        systemModel: fakeSystem
        optionModel: fakeOptions
        changeModel: fakeChanges

        setupModel: FakeModel {
            property var picked: null

            signal state_changed

            of: "SetupModel"
        }
        imagesModel: FakeModel {
            property var formats: []
            property string error: ""
            property string file: ""
            property string format: ""
            property bool loading: false
            property bool saving: false
            property string host: ""
            property bool failed: false

            function load_formats(host: string): void {
            }

            of: "ImagesModel"
        }
        generationsModel: FakeModel {
            property var generations: like("generations", [
                {},
                {},
                {}
            ])

            function load_generations(): void {
            }

            of: "GenerationsModel"
        }
        inputsModel: FakeModel {
            property var inputs: []

            function load(force: bool): void {
            }

            of: "InputsModel"
        }
        packageModel: FakeModel {
            property int revision: 0
            property bool installed: false

            function details(attr: string): var {
                return like("details", {
                    attr: attr,
                    installed: installed
                });
            }

            of: "PackageModel"
            helpers: ["installed"]
        }
        pinsModel: FakePins {
        }
        hardwareModel: FakeHardware {
        }
    }

    Component {
        id: actionsPage

        ActionsPage {
            app: fakeApp
            anchors.fill: parent
        }
    }

    TestCase {
        function init(): void {
            fakeOptions.shown = [];
            fakeOptions.requested = [];
            fakeChanges.staged = [];
            fakeApp.section = "actions";
            fakeApp.inputsModel.inputs = [];
        }

        function open(): var {
            const page = createTemporaryObject(actionsPage, root);
            verify(page !== null);
            return page;
        }

        function test_oneSentenceStandsForAHostWithoutImages(): void {
            fakeSystem.capabilities = fakeSystem.like("capabilities", {
                images: true,
                generations: true
            });
            const page = open();
            tryVerify(() => findChild(page, "noFormats").visible);
            fakeApp.imagesModel.formats = ["iso"];
            verify(!findChild(page, "noFormats").visible);
            fakeApp.imagesModel.formats = [];
            fakeSystem.capabilities = fakeSystem.like("capabilities", {
                images: false,
                generations: true
            });
        }

        function test_onlyAFailedImageIsReported(): void {
            fakeSystem.capabilities = fakeSystem.like("capabilities", {
                images: true,
                generations: true
            });
            const page = open();
            verify(!findChild(page, "imageFailed").visible);
            fakeApp.imagesModel.format = "iso";
            fakeApp.imagesModel.host = "alpha";
            fakeApp.imagesModel.failed = true;
            tryVerify(() => findChild(page, "imageFailed").visible);
            const shown = findChild(page, "imageFailed").text;
            verify(shown.includes("The Live ISO image of alpha was not built."), shown);
            fakeApp.imagesModel.failed = false;
            fakeSystem.capabilities = fakeSystem.like("capabilities", {
                images: false,
                generations: true
            });
        }

        function test_thePageHandsOverWhatItKnows(): void {
            open();
            compare(fakeOptions.asked, [3, 0, ["a.touched"]]);

            fakeApp.inputsModel.inputs = [
                {
                    name: "other",
                    last_modified: 1577836800
                },
                {
                    name: "nixpkgs"
                }
            ];
            compare(fakeOptions.asked[1], 0);

            fakeApp.inputsModel.inputs = [
                {
                    name: "nixpkgs",
                    last_modified: Date.now() / 1000 - 40.5 * 86400
                }
            ];
            compare(fakeOptions.asked[1], 40);
        }

        function test_anInstalledNhIsNotRecommended(): void {
            fakeApp.packageModel.installed = true;
            open();
            compare(fakeOptions.asked[2], ["a.touched", "programs.nh.enable"]);
            fakeApp.packageModel.installed = false;
        }

        function test_onlyUnknownValuesAreRequested(): void {
            open();
            compare(fakeOptions.requested, ["a.unknown"]);
        }

        function test_aRecommendationIsStagedWithItsExtra(): void {
            fakeOptions.shown = [
                {
                    key: "clean",
                    count: 0,
                    option: "programs.nh.clean.enable",
                    input: "true",
                    also: {
                        option: "programs.nh.clean.user",
                        type: "null or string",
                        input: "alice"
                    }
                }
            ];
            const page = open();
            const button = findChild(page, "followRecommendation");
            verify(button !== null);
            compare(button.text, "Stage");

            button.clicked();
            compare(fakeChanges.staged, [["programs.nh.clean.user", "null or string", "alice"], ["programs.nh.clean.enable", "boolean", "true"]]);
        }

        function test_aRecommendationOpensItsPage(): void {
            fakeOptions.shown = [
                {
                    key: "generations",
                    count: 21,
                    section: "cleanup"
                }
            ];
            const button = findChild(open(), "followRecommendation");
            compare(button.text, "Open Cleanup");
            button.clicked();
            compare(fakeApp.section, "cleanup");
        }

        function test_theTextsNameTheirNumbers(): void {
            const describe = (key, count) => Recommendations.describe({
                    key: key,
                    count: count,
                    examples: ["a.b", "c.d"]
                });
            compare(describe("fix-docs", 7).title, "Fix the documentation of 7 of your options");
            verify(describe("fix-docs", 7).text.endsWith("First ones: a.b, c.d"));
            compare(describe("generations", 21).title, "21 system generations are kept");
            compare(describe("home-generations", 21).title, "21 generations of your home are kept");
            compare(describe("inputs", 31).title, "nixpkgs is 31 days old");
            verify(describe("manual", 0).text.includes("a few seconds"));
            verify(describe("manual", 1).text.includes("Fix the option documentation above first"));
        }

        name: "RecommendationsTests"
        when: windowShown
    }
}
