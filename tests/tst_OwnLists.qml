import QtQuick
import QtTest

import "../src/qml/pages/packages"

Item {
    id: root

    width: 800
    height: 600

    FakeOwnFiles {
        id: fakeOwn
    }

    QtObject {
        id: fakeStack

        property var pages: []

        function push(page: var): void {
            fakeStack.pages = fakeStack.pages.concat([page]);
        }

        function removePage(page: var): void {
            fakeStack.pages = fakeStack.pages.filter(each => each !== page);
        }
    }

    FakeApp {
        id: fakeApp

        ownFilesModel: fakeOwn
        pageStack: fakeStack
        pageParent: root

        systemModel: FakeModel {
            property bool running: false
            property string host: "alpha"
            property var capabilities: like("capabilities", {
                whole_system: true
            })

            of: "SystemModel"
        }
        packageModel: FakeModel {
            property var users: like("users", [
                {
                    name: "alice",
                    place: "home:alice"
                }
            ])
            property var installed: []

            function details(attr: string): var {
                return like("details", {
                    installed: fakeApp.packageModel.installed.includes(attr)
                });
            }

            of: "PackageModel"
            helpers: ["installed"]
        }
    }

    QtObject {
        id: fakeDetails

        readonly property var app: fakeApp
        readonly property var packages: fakeApp.packageModel
        property string attr: "git"
        property string pkgState: ""
        property string specialisation: ""
        property var info: ({})
        readonly property var meta: ({})
        readonly property string source: ""
        readonly property string homepage: ""
        readonly property var scopes: []
        readonly property var changes: FakeModel {
            readonly property int revision: 0

            function source_list(): var {
                return like("source_list", []);
            }

            function package_state(attr: string): string {
                return "";
            }

            of: "ChangeModel"
        }
    }

    Component {
        id: buttonsComponent

        PackageActions {
            width: root.width
            details: fakeDetails
        }
    }

    TestCase {
        function init(): void {
            fakeOwn.reset();
            fakeStack.pages = [];
            fakeApp.packageModel.installed = [];
            fakeDetails.attr = "git";
            fakeDetails.pkgState = "";
            fakeDetails.specialisation = "";
            fakeDetails.info = state([]);
        }

        function cleanup(): void {
            for (const page of fakeStack.pages)
                page.destroy();
        }

        function state(installedIn: var): var {
            return {
                state: "ready",
                installedIn: installedIn
            };
        }

        function found(lists: var): void {
            fakeOwn.view = fakeOwn.state({
                lists: Object.assign({
                    looking: false,
                    places: [],
                    elsewhere: [],
                    error: ""
                }, lists)
            });
        }

        function test_aPackageIsAddedAtTheChosenPlace(): void {
            const buttons = createTemporaryObject(buttonsComponent, root);
            verify(!findChild(buttons, "removeFromMyFile").visible);
            fakeDetails.specialisation = "user:bob";
            findChild(buttons, "addPackage").myFile.trigger();
            compare(fakeOwn.calls, [["look_for_lists", "git", ["user:bob"], true]]);
            compare(fakeStack.pages.length, 1);
        }

        function test_aPackageIsLookedForEverywhere(): void {
            fakeDetails.attr = "kdePackages.kate";
            fakeApp.packageModel.installed = ["kate"];
            fakeDetails.info = state([""]);
            const buttons = createTemporaryObject(buttonsComponent, root);
            verify(!findChild(buttons, "addPackage").myFile.enabled);
            findChild(buttons, "removeFromMyFile").clicked();
            compare(fakeOwn.calls, [["look_for_lists", "kdePackages.kate", ["", "home:alice"], false]]);
        }

        function test_nothingIsOfferedWhereItDoesNotBelong(): void {
            fakeApp.packageModel.installed = ["git"];
            const buttons = createTemporaryObject(buttonsComponent, root);
            verify(findChild(buttons, "removeFromMyFile").visible);

            fakeDetails.specialisation = "gaming";
            verify(!findChild(buttons, "removeFromMyFile").visible);
            fakeDetails.specialisation = "";
            fakeDetails.info = {
                state: "error"
            };
            verify(!findChild(buttons, "addPackage").myFile.enabled);
            fakeDetails.info = state([]);
            fakeDetails.pkgState = "managed";
            verify(!findChild(buttons, "addPackage").myFile.enabled);
        }

        function test_aFileIsChosenAndReviewed(): void {
            const buttons = createTemporaryObject(buttonsComponent, root);
            findChild(buttons, "addPackage").myFile.trigger();
            const page = fakeStack.pages[0];
            found({
                looking: true
            });
            verify(findChild(page, "listsPlaceholder").busy);

            found({
                places: [
                    {
                        file: "a%2.nix",
                        option: "environment.systemPackages",
                        fresh: true,
                        refusal: ""
                    },
                    {
                        file: "b.nix",
                        option: "environment.systemPackages",
                        fresh: false,
                        refusal: "not <b>allowed</b>"
                    }
                ],
                elsewhere: [
                    {
                        option: "home.packages",
                        file: "home.nix"
                    }
                ]
            });
            verify(!findChild(page, "listsPlaceholder").visible);
            verify(findChild(page, "listElsewhere").text.includes("home.nix"));

            const rows = findChild(page, "listPlace").parent.parent.children;
            const buttonsOfRows = Array.from(rows).map(row => findChild(row, "listPlace")).filter(button => button !== null);
            compare(buttonsOfRows.map(button => button.text), ["New List in a%2.nix", "b.nix"]);
            compare(buttonsOfRows.map(button => button.enabled), [true, false]);

            buttonsOfRows[0].clicked();
            compare(fakeOwn.calls[1], ["plan_list", "environment.systemPackages", "a%2.nix"]);
            compare(fakeStack.pages.length, 2);

            fakeOwn.settle("writing");
            compare(fakeStack.pages.length, 2);
            fakeOwn.settle("checking");
            compare(fakeStack.pages.length, 1);
            page.destroy();
        }

        function test_anErrorIsShownPlain(): void {
            fakeApp.packageModel.installed = ["git"];
            const buttons = createTemporaryObject(buttonsComponent, root);
            findChild(buttons, "removeFromMyFile").clicked();
            const placeholder = findChild(fakeStack.pages[0], "listsPlaceholder");
            compare(placeholder.text, "No file of yours lists this package");
            found({
                error: "no <b>nix</b>"
            });
            verify(placeholder.explanation.includes("&lt;b&gt;"));
        }

        name: "OwnLists"
        when: windowShown
    }
}
