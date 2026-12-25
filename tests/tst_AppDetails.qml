import QtQuick
import QtTest

import "../src/qml/pages"

Item {
    id: root

    width: 600
    height: 600

    QtObject {
        id: fakeApp

        readonly property QtObject catalogModel: QtObject {
            function app(attr: string, id: string): var {
                return id === "org.kde.kate" ? {
                    name: "Kate",
                    summary: "Text <b>editor",
                    icon: "",
                    description: "For <i>programmers",
                    homepage: "https://example.org"
                } : null;
            }
        }
        readonly property QtObject packageModel: QtObject {
            readonly property int revision: 0
            readonly property var users: []

            function details(attr: string): var {
                return {
                    state: "ready",
                    installed: false,
                    meta: {
                        longDescription: "From nixpkgs"
                    }
                };
            }

            function request_details(attr: string): void {
            }

            function problems(attr: string): var {
                return [];
            }
        }
        readonly property QtObject changeModel: QtObject {
            readonly property int revision: 0

            function package_state(attr: string): string {
                return "";
            }

            function setting(name: string, specialisation: string): var {
                return {
                    state: ""
                };
            }

            function customised(attr: string): string {
                return "overlay";
            }

            function package_states(attr: string): var {
                return [];
            }

            function specialisations(): var {
                return [];
            }

            function source_list(): var {
                return [];
            }
        }
        readonly property QtObject optionModel: QtObject {
            readonly property int revision: 0

            function module_for(attr: string, prefix: string): string {
                return "";
            }
        }
        readonly property FakePins pinsModel: FakePins {
        }
        readonly property var systemModel: ({
                kind: "nixos",
                capabilities: {
                    specialisations: true
                }
            })

        function docText(text: string): string {
            return text;
        }
    }

    Component {
        id: pageComponent

        PackageDetailsPage {
            width: root.width
            height: root.height
            app: fakeApp
            attr: "kdePackages.kate"
        }
    }

    TestCase {
        function test_anAppShowsItsOwnTextsPlain(): void {
            const page = createTemporaryObject(pageComponent, root, {
                appId: "org.kde.kate"
            });
            const description = findChild(page, "appDescription");
            compare(page.title, "Kate");
            compare(findChild(page, "appHeading").text, "Kate");
            compare(description.text, "For <i>programmers");
            compare(description.textFormat, Text.PlainText);
            compare(page.homepage, "https://example.org");
            verify(!findChild(page, "packageSetNote").visible);
        }

        function test_aPackageOutsideOfTheListStaysAsItWas(): void {
            const page = createTemporaryObject(pageComponent, root);
            compare(page.title, "kdePackages.kate");
            verify(!findChild(page, "appHeading").visible);
            verify(!findChild(page, "appDescription").visible);
            verify(findChild(page, "packageSetNote").visible);
        }

        name: "AppDetails"
        when: windowShown
    }
}
