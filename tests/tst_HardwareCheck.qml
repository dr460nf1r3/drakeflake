import QtQuick
import QtTest

import "../src/qml/pages/actions"

Item {
    id: root

    width: 700
    height: 900

    FakeHardware {
        id: fakeHardware
    }

    FakeModel {
        id: fakeOptions

        property bool values_ready: true
        property int revision: 0
        property var asked: []
        property var requested: []
        property var shown: []

        signal state_changed

        function hardware_options(signs: var): var {
            return fakeOptions.like("hardware_options", ["a.known", "a.staged", "a.unknown"]);
        }

        function hardware_checks(signs: var, touched: var): var {
            fakeOptions.asked = [signs, touched];
            return fakeOptions.like("hardware_checks", fakeOptions.shown);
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
        property string refusal: ""

        function option_state(name: string): string {
            return name === "a.staged" ? "set" : "";
        }

        function host_scope_allowed(name: string): bool {
            return name !== "a.everywhere";
        }

        function stage_setting(name: string, type: string, input: string, settings: var): string {
            fakeChanges.staged.push([name, type, input, settings]);
            return fakeChanges.refusal;
        }

        of: "ChangeModel"
        helpers: ["staged", "refusal"]
    }

    FakeApp {
        id: fakeApp

        hardwareModel: fakeHardware
        optionModel: fakeOptions
        changeModel: fakeChanges

        systemModel: FakeModel {
            property string host: "alpha"

            of: "SystemModel"
        }
        pinsModel: FakePins {
        }
        recipesModel: FakeModel {
            property var list: null

            of: "RecipesModel"
        }
    }

    Component {
        id: checkComponent

        HardwareCheck {
            width: root.width
            app: fakeApp
            severalSystems: false
        }
    }

    TestCase {
        property QtObject recipesPage: QtObject {
            property var opened: []

            function show(id: string): void {
                opened = opened.concat([id]);
            }
        }

        function facts(changes: var): var {
            return fakeHardware.like("facts", Object.assign({
                name: "LENOVO ThinkPad T480",
                laptop: true,
                cpu: "intel",
                memory: 16685600768,
                firmware: "uefi",
                secureBoot: "off",
                tpm: 2,
                graphics: [
                    {
                        vendor: "nvidia",
                        id: "10de:1d10",
                        address: "0000:01:00.0"
                    }
                ],
                disks: [
                    {
                        name: "nvme0n1",
                        medium: "solid",
                        trim: true
                    }
                ],
                wireless: true,
                bluetooth: false,
                batteries: ["BAT0"]
            }, changes));
        }

        function init(): void {
            fakeHardware.loading = false;
            fakeHardware.error = "";
            fakeHardware.facts = facts({});
            fakeHardware.signs = ["real"];
            fakeHardware.findings = [];
            fakeOptions.shown = [];
            fakeOptions.requested = [];
            fakeChanges.staged = [];
            fakeChanges.refusal = "";
            fakeApp.section = "actions";
            fakeApp.shown = [];
            fakeApp.recipesModel.list = null;
        }

        function open(): var {
            const check = createTemporaryObject(checkComponent, root);
            verify(check !== null);
            return check;
        }

        function texts(item: var, name: string): var {
            const own = item.objectName === name ? [item.text] : [];
            return own.concat(...Array.from(item.children).map(child => texts(child, name)));
        }

        function test_aSystemOfAnotherComputerShowsNothing(): void {
            fakeHardware.facts = null;
            verify(!open().visible);
        }

        function test_theFactsAreListedAndUnknownOnesLeftOut(): void {
            const check = open();
            compare(texts(check, "hardwareFact"), ["LENOVO ThinkPad T480", "Intel", "16 GiB", "NVIDIA", "nvme0n1 (SSD, trim)", "UEFI, Secure Boot is off", "version 2", "Wi-Fi", "BAT0"]);

            fakeHardware.facts = facts({
                name: "",
                cpu: "",
                memory: 0,
                firmware: "",
                tpm: 0,
                graphics: [],
                disks: [],
                wireless: false,
                batteries: []
            });
            compare(texts(check, "hardwareFact"), []);
        }

        function test_twoChipsShowTheBusIdsOfTheOption(): void {
            const check = open();
            fakeHardware.facts = facts({
                graphics: [
                    {
                        vendor: "intel",
                        id: "8086:5917",
                        address: "0000:00:02.0"
                    },
                    {
                        vendor: "nvidia",
                        id: "10de:1d10",
                        address: "0001:1f:00.0"
                    }
                ]
            });
            verify(texts(check, "hardwareFact").includes("Intel (PCI:0:2:0), NVIDIA (PCI:31@1:0:0)"));
        }

        function test_aVirtualMachineIsNamedAsOne(): void {
            const check = open();
            const intro = findChild(check, "hardwareIntro");
            verify(!intro.text.includes("virtual machine"));
            fakeHardware.facts = facts({
                virtual: true
            });
            verify(intro.text.includes("virtual machine"));
        }

        function test_onlyUnknownValuesAreRequestedAndStagedOnesAreHandedOver(): void {
            open();
            compare(fakeOptions.requested, ["a.unknown"]);
            compare(fakeOptions.asked, [["real"], ["a.staged"]]);
        }

        function test_aProposalIsStagedForThisHost_data(): var {
            return [
                {
                    tag: "limited",
                    option: "a.known",
                    host: "alpha"
                },
                {
                    tag: "not limited",
                    option: "a.everywhere",
                    host: ""
                }
            ];
        }

        function test_aProposalIsStagedForThisHost(data: var): void {
            fakeOptions.shown = [
                {
                    key: "microcode",
                    state: "stage",
                    option: data.option,
                    input: "true",
                    mode: "typed"
                }
            ];
            const button = findChild(open(), "followProposal");
            compare(button.text, "Stage");
            button.clicked();
            compare(fakeChanges.staged, [[data.option, "boolean", "true",
                    {
                        mode: "typed",
                        host: data.host
                    }
                ]]);
            compare(fakeApp.section, "changes");
        }

        function test_aRefusedProposalSaysWhyAndStays(): void {
            fakeOptions.shown = [
                {
                    key: "trim",
                    state: "stage",
                    option: "a.known",
                    input: "true",
                    mode: "typed"
                }
            ];
            fakeChanges.refusal = "refused";
            const check = open();
            findChild(check, "followProposal").clicked();
            compare(fakeApp.section, "actions");
            verify(findChild(check, "stageError").visible);
        }

        function test_anNvidiaChipOpensTheGuideAndStagesNothing(): void {
            fakeOptions.shown = [
                {
                    key: "nvidia",
                    state: "guide"
                }
            ];
            const button = findChild(open(), "followProposal");
            compare(button.text, "Open the Guide");
            button.clicked();
            compare(fakeApp.shownOf("doc"), ["maintenance.md"]);
            compare(fakeChanges.staged, []);
        }

        function test_anNvidiaChipOpensItsRecipeWhereItWorks(): void {
            fakeOptions.shown = [
                {
                    key: "nvidia",
                    state: "guide"
                }
            ];
            fakeApp.sectionPages = {
                recipes: recipesPage
            };
            const listed = missing => fakeApp.recipesModel.like("list", [
                    {
                        id: "nvidia",
                        category: "gaming",
                        title: "Use my NVIDIA card",
                        missing: missing
                    }
                ]);
            fakeApp.recipesModel.list = listed({
                kind: "option",
                name: "hardware.nvidia.open"
            });
            const button = findChild(open(), "followProposal");
            compare(button.text, "Open the Guide");

            fakeApp.recipesModel.list = listed(null);
            compare(button.text, "Open the Recipe");
            button.clicked();
            compare(fakeApp.section, "recipes");
            compare(recipesPage.opened, ["nvidia"]);
            compare(fakeApp.shownOf("doc"), []);
        }

        function test_whatIsFineIsNamedWithoutAButton(): void {
            fakeOptions.shown = [
                {
                    key: "trim",
                    state: "fine"
                },
                {
                    key: "firmware",
                    state: "fine"
                }
            ];
            const check = open();
            compare(findChild(check, "hardwareFine").text, "Already set up: weekly trim, firmware files.");
            compare(findChild(check, "followProposal"), null);
        }

        function test_aFindingIsPlainTextWithoutAButton(): void {
            const check = open();
            fakeHardware.findings = [
                {
                    key: "missing-disk",
                    point: "/<b>home</b>",
                    device: "/dev/disk/by-uuid/%1"
                },
                {
                    key: "no-driver",
                    kind: "network",
                    id: "14c3:0616"
                }
            ];
            tryVerify(() => findChild(check, "finding-no-driver") !== null);
            const finding = findChild(check, "finding-missing-disk");
            const title = findChild(finding, "cardTitle");
            compare(title.text, "The disk of /<b>home</b> does not exist");
            compare(title.textFormat, Text.PlainText);
            compare(findChild(finding, "cardCode").text, "/dev/disk/by-uuid/%1");
            verify(!finding.button.visible);
            const driver = findChild(check, "finding-no-driver");
            compare(findChild(driver, "cardTitle").text, "A network device has no driver");
            compare(findChild(driver, "cardCode").text, "14c3:0616");
        }

        function test_aComparisonThatFailedKeepsTheFacts(): void {
            fakeHardware.error = "no evaluation";
            const check = open();
            verify(findChild(check, "compareError").visible);
            verify(texts(check, "hardwareFact").length > 0);
        }

        name: "HardwareCheck"
        when: windowShown
    }
}
