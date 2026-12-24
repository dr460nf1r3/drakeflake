import QtQuick
import QtQuick.Controls as Controls
import QtTest

import "../src/qml/pages"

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

        function specialisations(): var {
            return Object.keys(fakeChanges.staged).filter(name => name.length > 0);
        }

        function package_states(attr: string): var {
            return fakeChanges.specialisations().map(name => ({
                        name: name,
                        state: fakeChanges.staged[name]
                    }));
        }

        function source_list(): var {
            return [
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

        function stage_package_in(attr: string, add: bool, specialisation: string): string {
            fakeChanges.staged[specialisation] = add ? "add" : "remove";
            fakeChanges.revision += 1;
            return "";
        }
    }

    QtObject {
        id: fakeApp

        readonly property var changeModel: fakeChanges
        readonly property var packageModel: QtObject {
            property int revision: 0

            function details(attr: string): var {
                return {
                    state: "ready",
                    installed: false,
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
        function init(): void {
            fakeChanges.staged = {};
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

        name: "PackageScope"
        when: windowShown
    }
}
