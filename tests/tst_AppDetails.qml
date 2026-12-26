import QtQuick
import QtTest

import "../src/qml/pages"
import "../src/qml/pages/packages"

Item {
    id: root

    width: 600
    height: 600

    FakeApp {
        id: fakeApp

        catalogModel: FakeModel {
            readonly property int revision: 0

            function app(attr: string, id: string): var {
                return like("app", id === "org.kde.kate" ? {
                    name: "Kate",
                    summary: "Text <b>editor",
                    icon: "",
                    theme_icon: Qt.resolvedUrl("fixtures/catalog/icons/kate.png").toString(),
                    description: "For <i>programmers",
                    homepage: "https://example.org"
                } : null);
            }

            of: "CatalogModel"
        }
        packageModel: FakeModel {
            readonly property int revision: 0
            readonly property var users: []

            function details(attr: string): var {
                return like("details", {
                    state: "ready",
                    installed: false,
                    meta: {
                        longDescription: "From nixpkgs",
                        version: "25.12.0",
                        licenses: ["GPL-2.0-or-later", "MIT"],
                        unfree: true
                    }
                });
            }

            function request_details(attr: string): void {
            }

            function problems(attr: string): var {
                return like("problems", []);
            }

            of: "PackageModel"
        }
        changeModel: FakeModel {
            readonly property int revision: 0

            function package_state(attr: string): string {
                return "";
            }

            function setting(name: string, specialisation: string): var {
                return like("setting", {
                    state: ""
                });
            }

            function customised(attr: string): string {
                return "overlay";
            }

            function package_states(attr: string): var {
                return like("package_states", []);
            }

            function specialisations(): var {
                return like("specialisations", []);
            }

            function source_list(): var {
                return like("source_list", []);
            }

            of: "ChangeModel"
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
        systemModel: FakeModel {
            property string kind: "nixos"
            property var capabilities: like("capabilities", {
                specialisations: true
            })

            of: "SystemModel"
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

    Component {
        id: aboutComponent

        AboutPackage {
            details: ({
                    app: fakeApp,
                    appInfo: {
                        summary: "Text editor"
                    },
                    info: {
                        state: "loading"
                    },
                    meta: {}
                })
        }
    }

    TestCase {
        function test_anAppShowsItsOwnTextsPlain(): void {
            const page = createTemporaryObject(pageComponent, root, {
                appId: "org.kde.kate"
            });
            const description = findChild(page, "appDescription");
            compare(page.title, "Kate");
            compare(description.text, "For <i>programmers");
            compare(description.textFormat, Text.PlainText);
            compare(page.homepage, "https://example.org");
            verify(findChild(page, "appThemeIcon").visible);
            verify(!findChild(page, "appFallback").visible);
            verify(!findChild(page, "packageSetNote").visible);
            compare(findChild(page, "packageFacts").text, "kdePackages.kate · 25.12.0");
            compare(findChild(page, "packageSummary").text, "Text <b>editor");
            compare(findChild(page, "packageSummary").textFormat, Text.PlainText);
        }

        function test_aRepeatedSummaryIsShownOnce(): void {
            const about = createTemporaryObject(aboutComponent, root);
            compare(about.added("Text editor."), "");
            compare(about.added("Text editor with tabs."), "Text editor with tabs.");
        }

        function test_aPackageOutsideOfTheListStaysAsItWas(): void {
            const page = createTemporaryObject(pageComponent, root);
            compare(page.title, "kdePackages.kate");
            compare(findChild(page, "packageFacts").text, "25.12.0");
            verify(!findChild(page, "appDescription").visible);
            verify(findChild(page, "packageSetNote").visible);
        }

        name: "AppDetails"
        when: windowShown
    }
}
