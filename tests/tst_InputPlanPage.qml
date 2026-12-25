import QtQuick
import QtTest

import "../src/qml/pages/inputs"

Item {
    id: root

    property string opened: ""
    property string section: ""

    width: 800
    height: 900

    FakeAdding {
        id: fakeInputs
    }

    QtObject {
        id: fakeApp

        readonly property var inputsModel: fakeInputs
        readonly property string highlightTheme: ""
        readonly property QtObject systemModel: QtObject {
            property bool running: false
            property string operation: ""
        }
        readonly property QtObject optionModel: QtObject {
            function open_in_editor(file: string, line: int): void {
                root.opened = file;
            }
        }

        function showSection(name: string): void {
            root.section = name;
        }
    }

    Component {
        id: pageComponent

        InputPlanPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    TestCase {
        function plan(properties: var): var {
            return Object.assign({
                name: "sops-nix",
                removes: false,
                changes: [
                    {
                        file: "flake.nix",
                        diff: "@@ -1 +1,2 @@\n+  inputs.sops-nix.url = \"github:Mic92/sops-nix\";",
                        more: 0
                    }
                ],
                modules: ["nixosModules.sops"],
                refusal: null
            }, properties);
        }

        function refusal(reason: string): var {
            return {
                refusal: {
                    reason: reason,
                    host: "alpha",
                    lines: "imports = [ inputs.sops-nix.nixosModules.sops ];"
                },
                modules: []
            };
        }

        function show(state: var): var {
            fakeInputs.adding = fakeInputs.state(state);
            fakeInputs.calls = [];
            const page = createTemporaryObject(pageComponent, root);
            verify(page !== null);
            return page;
        }

        function apply(page: var): var {
            return page.actions.find(action => action.objectName === "applyChanges");
        }

        function init(): void {
            root.opened = "";
            root.section = "";
            fakeApp.systemModel.running = false;
            fakeApp.systemModel.operation = "";
        }

        function test_theDiffComesBeforeTheWrite(): void {
            const page = show({
                running: true
            });
            verify(findChild(page, "reviewPlaceholder").visible);
            verify(!apply(page).visible);

            fakeInputs.adding = fakeInputs.state({
                plan: plan({})
            });
            compare(findChild(page, "changedFile").text, "flake.nix");
            verify(!findChild(page, "planRefusal").visible);
            compare(fakeInputs.calls, []);
            apply(page).trigger();
            compare(fakeInputs.calls, ["write"]);

            fakeApp.systemModel.running = true;
            fakeApp.systemModel.operation = "fix-flake";
            verify(findChild(page, "reviewPlaceholder").visible && !apply(page).enabled);
        }

        function test_theModulesWaitOnTheChangesPage(): void {
            const page = show({
                plan: plan({}),
                done: true
            });
            const message = findChild(page, "planDone");
            verify(message.visible && !apply(page).visible);
            message.actions[0].trigger();
            compare(root.section, "changes");
        }

        function test_aHostWithoutInputsGetsTheLinesToAdd(): void {
            const page = show({
                plan: plan(refusal("no-inputs"))
            });
            verify(findChild(page, "refusalReason").text.includes("alpha"));
            compare(findChild(page, "specialArgs").lines, "specialArgs = { inherit inputs; };");
            verify(findChild(page, "specialArgs").visible && findChild(page, "importLines").visible);
            verify(apply(page).visible);
            findChild(page, "openFlake").clicked();
            compare(root.opened, "/flake/flake.nix");
        }

        function test_modulesOfAnotherSystemHaveNoLines(): void {
            const page = show({
                plan: plan(refusal("other-system"))
            });
            verify(!findChild(page, "specialArgs").visible && !findChild(page, "importLines").visible);
        }

        function test_aShapeThatIsNotEditedShowsTheLines(): void {
            const page = show({
                error: "written in a way <b>",
                lines: "inputs.sops-nix.url = \"github:Mic92/sops-nix\";"
            });
            verify(findChild(page, "reviewProblem").text.includes("&lt;b&gt;"));
            verify(findChild(page, "linesByHand").visible && findChild(page, "openFlake").visible);
            verify(!apply(page).visible);
        }

        function test_aRemovalSaysSoWhenDone(): void {
            const page = show({
                plan: plan({
                    removes: true,
                    modules: []
                }),
                done: true
            });
            verify(findChild(page, "planDone").text.includes("no longer"));
            verify(!findChild(page, "planDone").actions[0].visible);
        }

        name: "InputPlanPage"
        when: windowShown
    }
}
