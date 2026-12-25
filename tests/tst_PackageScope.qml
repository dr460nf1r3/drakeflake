import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/pages"
import "../src/qml/pages/packages/places.js" as Places

Item {
    id: root

    function applicationWindow(): var {
        return {
            overlay: root.Controls.Overlay.overlay
        };
    }

    width: 1000
    height: 700

    QtObject {
        id: fakeChanges

        property int revision: 0
        property var staged: ({})
        property string unstaged: ""
        property bool pinned: true

        function specialisations(): var {
            return Object.keys(fakeChanges.staged).filter(name => name.length > 0 && !name.includes(":"));
        }

        function setting(name: string, specialisation: string): var {
            return {
                state: ""
            };
        }

        function unstage(key: string): void {
            fakeChanges.unstaged = key;
        }

        function package_states(attr: string): var {
            return Object.keys(fakeChanges.staged).filter(name => name.length > 0).map(name => ({
                        name: name,
                        state: fakeChanges.staged[name]
                    }));
        }

        function source_list(): var {
            return !fakeChanges.pinned ? [] : [
                {
                    label: "nixos-unstable",
                    packages: [
                        {
                            name: "git",
                            note: ""
                        }
                    ],
                    modules: []
                }
            ];
        }

        function package_state(attr: string): string {
            return fakeChanges.staged[""] ?? "";
        }

        function customised(attr: string): string {
            return "";
        }

        function stage_package_in(attr: string, add: bool, specialisation: string): string {
            fakeChanges.staged = Object.assign({}, fakeChanges.staged, {
                [specialisation]: add ? "add" : "remove"
            });
            fakeChanges.revision += 1;
            return "";
        }
    }

    QtObject {
        id: fakeApp

        readonly property var changeModel: fakeChanges
        readonly property var packageModel: QtObject {
            property int revision: 0
            property var users: []
            property var installedIn: []

            function problems(attr: string): var {
                return [];
            }

            function details(attr: string): var {
                return {
                    state: "ready",
                    installed: installedIn.length > 0,
                    installedIn: installedIn,
                    meta: {}
                };
            }

            function request_details(attr: string): void {
            }
        }
        property var systemModel: ({
                capabilities: {
                    specialisations: true
                }
            })
        readonly property var optionModel: QtObject {
            readonly property int revision: 0

            function module_for(attr: string, prefix: string): string {
                return "";
            }
        }
        readonly property var homeModel: fakeApp.optionModel
        readonly property FakePins pinsModel: FakePins {
        }
        readonly property var catalogModel: null
        readonly property var pageStack: null
        readonly property bool vibrancy: false

        function docText(text: string): string {
            return text;
        }
    }

    Component {
        id: pageComponent

        PackageDetailsPage {
            app: fakeApp
            attr: "git"
            anchors.fill: parent
        }
    }

    TestCase {
        function test_aHomeOnItsOwnIsNamed(): void {
            compare(Places.addLabel("", true), "Add to System");
            compare(Places.addLabel("", false), "Add to Your Home");
            compare(Places.removeLabel("", false), "Remove from Your Home");
            compare(Places.addLabel("home:alice", true), "Add to User alice");
        }

        function init(): void {
            fakeChanges.staged = {};
            fakeChanges.pinned = true;
            fakeApp.packageModel.users = [];
            fakeApp.packageModel.installedIn = [];
            fakeApp.systemModel = {
                capabilities: {
                    specialisations: true
                }
            };
        }

        function test_aPackageIsAddedOnlyToTheChosenSpecialisation(): void {
            const page = createTemporaryObject(pageComponent, root);
            const box = findChild(page, "packageScopeBox");
            box.specialisationPicked("gaming");
            const add = findChild(page, "addPackage");
            compare(add.text, qsTr("Add to Specialisation"));
            add.clicked();
            compare(page.pkgState, "add");

            page.specialisation = "";
            compare(page.pkgState, "");
            verify(findChild(page, "packageScope").text.includes("gaming"));
        }

        function test_anotherSourceIsOnlyForTheWholeSystem(): void {
            const page = createTemporaryObject(pageComponent, root);
            const other = findChild(page, "otherChannel");
            const note = findChild(page, "wholeSystemOnly");
            fakeChanges.staged = {
                "": "managed",
                gaming: "managed"
            };
            fakeChanges.revision += 1;
            verify(findChild(page, "packageSource").visible);
            verify(findChild(page, "normalPackage").visible);
            verify(other.enabled && !note.visible);

            page.specialisation = "gaming";
            verify(!findChild(page, "packageSource").visible);
            verify(!findChild(page, "normalPackage").visible);
            verify(!other.enabled && note.visible);
        }

        function test_withoutSpecialisationsThereIsNoChoice(): void {
            fakeApp.systemModel = {
                capabilities: {
                    specialisations: false
                }
            };
            const page = createTemporaryObject(pageComponent, root);
            verify(!findChild(page, "packageScopeBox").visible);
            verify(findChild(page, "addPackage").visible);
        }

        function test_aUserIsAPlaceOfItsOwn(): void {
            fakeApp.packageModel.users = [
                {
                    name: "alice",
                    place: "home:alice"
                }
            ];
            fakeApp.packageModel.installedIn = [""];
            fakeApp.systemModel = {
                home_user: "",
                capabilities: {
                    specialisations: false
                }
            };
            const page = createTemporaryObject(pageComponent, root);
            const box = findChild(page, "packageScopeBox");
            const add = findChild(page, "addPackage");
            verify(box.visible && !add.visible);
            compare(box.options.map(option => option.value), ["", "home:alice"]);

            box.picked("home:alice");
            compare(box.currentLabel, qsTr("User %1").arg("alice"));
            verify(findChild(page, "wholeSystemOnly").visible);
            compare(add.text, qsTr("Add to User %1").arg("alice"));
            add.clicked();
            compare(fakeChanges.staged["home:alice"], "add");
            findChild(page, "undoPackage").clicked();
            compare(fakeChanges.unstaged, "home-package:alice:git");

            page.specialisation = "";
            compare(findChild(page, "packageScope").text, qsTr("for user %1").arg("alice"));
        }

        function test_aPackageMovesInOneClick(): void {
            fakeChanges.pinned = false;
            fakeChanges.staged = {
                "": "managed"
            };
            const page = createTemporaryObject(pageComponent, root);
            verify(!findChild(page, "movePackage"));
            page.specialisation = "user:bob";
            const move = findChild(page, "movePackage");
            compare(move.text, qsTr("Move Here From the System"));
            move.clicked();
            compare(fakeChanges.staged, {
                "": "remove",
                "user:bob": "add"
            });

            page.specialisation = "gaming";
            verify(!findChild(page, "movePackage"));
        }

        function test_aPinnedPackageDoesNotMove(): void {
            fakeChanges.staged = {
                "": "managed"
            };
            const page = createTemporaryObject(pageComponent, root);
            page.specialisation = "home:alice";
            verify(!findChild(page, "movePackage"));
        }

        name: "PackageScope"
        when: windowShown
    }
}
