import QtQuick
import QtTest

import "../src/qml/pages/inputs"
import "../src/qml/pages/inputs/known.js" as Known

Item {
    id: root

    width: 800
    height: 1200

    FakeAdding {
        id: fakeInputs
    }

    FakeApp {
        id: fakeApp

        inputsModel: fakeInputs

        systemModel: FakeModel {
            property bool running: false
            property string kind: "nixos"

            of: "SystemModel"
        }
    }

    Component {
        id: pageComponent

        AddInputPage {
            app: fakeApp
            width: root.width
            height: root.height
        }
    }

    SignalSpy {
        id: reviewSpy

        signalName: "reviewRequested"
    }

    TestCase {
        function show(): var {
            const page = createTemporaryObject(pageComponent, root);
            verify(page !== null);
            fakeInputs.calls = [];
            return page;
        }

        function review(page: var): var {
            return page.actions.find(action => action.objectName === "reviewInput");
        }

        function init(): void {
            fakeInputs.adding = fakeInputs.state({});
        }

        function test_aFlakeIsReadOnlyAfterAClick(): void {
            const page = show();
            verify(!findChild(page, "readFlake").enabled);

            findChild(page, "knownFlakes").picked("github:Mic92/sops-nix");
            compare(fakeInputs.calls, []);
            findChild(page, "readFlake").clicked();
            compare(fakeInputs.calls, ["read github:Mic92/sops-nix"]);

            fakeInputs.adding = fakeInputs.state({
                running: true
            });
            verify(findChild(page, "readingFlake").visible);
            findChild(page, "readFlake").clicked();
            compare(fakeInputs.calls[1], "stop");
        }

        function test_theChoiceGoesIntoTheReview(): void {
            const page = show();
            verify(!review(page).visible);
            fakeInputs.adding = fakeInputs.state({
                offer: fakeInputs.offer({})
            });
            compare(findChild(page, "offerDescription").text, "Integrates <b>sops</b> into nixos");
            verify(findChild(page, "followChoice").checked);

            const chooser = findChild(page, "moduleChooser");
            compare(chooser.modules.map(module => module.id), ["nixosModules:default", "nixosModules:sops", "homeModules:sops"]);
            chooser.choose("nixosModules:sops", true);
            findChild(page, "inputName").text = "secrets";
            findChild(page, "inputName").textEdited();

            reviewSpy.target = page;
            reviewSpy.clear();
            review(page).trigger();
            compare(reviewSpy.count, 1);
            compare(fakeInputs.calls, ["plan " + JSON.stringify({
                    name: "secrets",
                    follows: ["nixpkgs"],
                    modules: ["nixosModules:sops"]
                })]);

            fakeInputs.adding = fakeInputs.state({
                offer: fakeInputs.offer({}),
                running: true
            });
            compare(findChild(page, "inputName").text, "secrets");
            compare(findChild(page, "moduleChooser").chosen, ["nixosModules:sops"]);
        }

        function test_anotherAddressHidesTheOffer(): void {
            const page = show();
            const address = findChild(page, "flakeReference");
            address.text = "github:Mic92/sops-nix";
            findChild(page, "readFlake").clicked();
            fakeInputs.adding = fakeInputs.state({
                offer: fakeInputs.offer({})
            });
            verify(review(page).visible);

            findChild(page, "knownFlakes").picked("github:nix-community/disko");
            verify(!review(page).visible);
            verify(!findChild(page, "offerDescription").visible);
            address.text = "github:Mic92/sops-nix";
            verify(review(page).visible);
        }

        function test_aLongListIsCutAndFiltered(): void {
            const page = show();
            const names = [];

            for (let i = 0; i < 400; i++)
                names.push("laptop-" + i);

            fakeInputs.adding = fakeInputs.state({
                offer: fakeInputs.offer({
                    outputs: [
                        {
                            kind: "nixosModules",
                            names: names
                        }
                    ]
                })
            });
            verify(findChild(page, "moreModules").visible);
            findChild(page, "moduleFilter").text = "laptop-399";
            compare(findChild(page, "moduleChooser").found.length, 1);
            verify(!findChild(page, "moreModules").visible);
        }

        function test_aFailureIsNamed(): void {
            const page = show();
            fakeInputs.adding = fakeInputs.state({
                error: "no <flake>"
            });
            verify(findChild(page, "readError").text.includes("&lt;flake&gt;"));
            verify(!review(page).visible);
        }

        function test_aMacGetsItsOwnModules(): void {
            const outputs = fakeInputs.offer({}).outputs;
            compare(Known.modules(outputs, "darwin").map(module => module.name), ["mac", "sops"]);
            compare(Known.modules(outputs, "unknown"), []);
            compare(Known.modules(outputs, "home").map(module => [module.name, module.home]), [["sops", false]]);
            compare(Known.others(outputs).length, 1);
        }

        name: "AddInputPage"
        when: windowShown
    }
}
