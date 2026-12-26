import QtQuick
import QtQuick.Controls as Controls
import QtTest
import org.kde.kirigami as Kirigami

import "../src/qml/main"
import "../src/qml/main/tour.js" as Steps
import "../src/qml/pages"

// The real pages, since a page that loses a control would leave the tour without its frame.
Item {
    id: root

    function applicationWindow(): var {
        return fakeWindow;
    }

    width: 900
    height: 700

    QtObject {
        id: fakeWindow

        readonly property Item overlay: root.Controls.Overlay.overlay
    }

    ListModel {
        id: options

        property FakeModel recorded: FakeModel {
            of: "OptionModel"
            fake: options
        }
        property int total: 0
        property int size: 1
        property int revision: 0
        property bool has_more: false
        property bool values_ready: true
        property string values_error: ""
        property string error: ""

        function namespaces(): var {
            return [];
        }

        function details(name: string): var {
            return options.recorded.like("details", name === "a.enable" ? {
                name: name,
                type: "boolean",
                kind: "bool",
                choices: [],
                userFiles: [],
                valueState: "ready",
                valueInput: "false"
            } : {});
        }

        function entry_parent(name: string): string {
            return "";
        }

        function related(query: string, count: int): var {
            return options.recorded.like("related", []);
        }

        function request_value(name: string): void {
        }
    }

    FakeSpecialisations {
        id: detailChanges

        property bool ready: true
    }

    ListModel {
        id: changes

        property FakeModel recorded: FakeModel {
            of: "ChangeModel"
            fake: changes
        }
        property int revision: 0
        property bool ready: true
        property int checks_pending: 0
        property int checks_failed: 0
        property string error: ""
        property var failed_check: null
        property var impact: changes.recorded.like("impact", {
            state: "none"
        })

        signal changed

        function managed_list(): var {
            return [];
        }

        function preview_files(): var {
            return changes.recorded.like("preview_files", {
                files: [
                    {
                        file: "drakeflake.nix",
                        text: "{ }"
                    }
                ],
                error: ""
            });
        }
    }

    FakeApp {
        id: fakeApp

        property string optionQuery: ""
        property string optionNamespace: ""
        property bool optionOnlyUser: false
        property bool optionShowTemplated: false
        property string homeQuery: ""
        property string homeNamespace: ""
        property bool homeOnlyUser: false
        property bool homeShowTemplated: false

        optionModel: options
        homeModel: options

        systemModel: FakeModel {
            property bool busy: false
            property bool running: false
            property bool target_ready: true
            property string flake: "/flake"
            property string host: "alpha"
            property string kind: "nixos"
            property string managed_path: ""
            property string target_error: ""
            property var home_users: like("home_users", ["alice"])
            property string home_user: "alice"
            property string home_state: "available"
            property string home_error: ""
            property var warnings: like("warnings", [])
            property var capabilities: like("capabilities", {
                native: true,
                whole_system: true,
                apply: ["save", "switch"],
                review: ["switch"],
                rebuild: ["switch"]
            })

            of: "SystemModel"
        }
        ownFilesModel: FakeModel {
            property var view: like("view", {})

            function look_at(name: string, type_name: string, files: var): void {
            }

            of: "OwnFilesModel"
        }
        tourModel: FakeModel {
            property var progress: like("progress", {})

            function save(progress: var): void {
            }

            of: "TourModel"
        }
        secretsModel: FakeModel {
            readonly property var host: like("host", {})
            readonly property bool reading: false

            function takes(name: string): bool {
                return false;
            }

            of: "SecretsModel"
        }
    }

    Component {
        id: optionsPage

        OptionsPage {
            app: fakeApp
        }
    }

    Component {
        id: homePage

        HomeManagerPage {
            app: fakeApp
        }
    }

    Component {
        id: detailsPage

        OptionDetailsPage {
            app: fakeApp
            optionName: "a.enable"
        }
    }

    Component {
        id: changesPage

        ChangesPage {
            app: fakeApp
        }
    }

    Component {
        id: previewPage

        PreviewPage {
            app: fakeApp
        }
    }

    Kirigami.PageRow {
        id: row

        anchors.fill: parent
        globalToolBar.style: Kirigami.ApplicationHeaderStyle.ToolBar
    }

    Component {
        id: tourComponent

        Tour {
            app: fakeApp
            active: true
            step: "find"
        }
    }

    TestCase {
        function init(): void {
            root.width = 900;
            fakeApp.pageStack = row;
        }

        function cleanup(): void {
            row.clear();
        }

        function opened(component: Component, changeModel: var): var {
            fakeApp.changeModel = changeModel;
            const page = createTemporaryObject(component, root);
            row.push(page);
            return page;
        }

        function test_eachStepFindsItsControl_data(): var {
            const view = state => Object.assign({
                    system: fakeApp.systemModel
                }, state);
            return [
                {
                    tag: "find",
                    page: optionsPage,
                    changes: detailChanges,
                    view: view({})
                },
                {
                    tag: "find in a home",
                    step: "find",
                    page: homePage,
                    changes: detailChanges,
                    view: view({})
                },
                {
                    tag: "read",
                    page: detailsPage,
                    changes: detailChanges,
                    view: view({})
                },
                {
                    tag: "stage",
                    page: detailsPage,
                    changes: detailChanges,
                    view: view({})
                },
                {
                    tag: "stage what was typed",
                    step: "stage",
                    page: detailsPage,
                    changes: detailChanges,
                    view: view({
                        typed: true
                    })
                },
                {
                    tag: "review",
                    page: changesPage,
                    changes: changes,
                    view: view({})
                },
                {
                    tag: "review the preview",
                    step: "review",
                    page: previewPage,
                    changes: changes,
                    view: view({
                        previewed: true
                    })
                },
                {
                    tag: "apply",
                    page: changesPage,
                    changes: changes,
                    view: view({})
                }
            ];
        }

        function test_eachStepFindsItsControl(data: var): void {
            const page = opened(data.page, data.changes);
            const key = Steps.anchor(data.step ?? data.tag, data.view);
            const spot = Steps.spot([page], key);
            verify(spot !== null, "the page has no anchor " + key);
            const isItem = typeof spot.anchor.mapToItem === "function";
            tryVerify(() => {
                const item = isItem ? spot.anchor : Steps.buttonOf(page.globalToolBarItem, spot.anchor);
                return item !== null && Steps.shownPart(item, root) !== null;
            }, 5000, key + " does not show");
        }

        function test_theFrameFollowsTheRealPages(): void {
            const list = opened(optionsPage, detailChanges);
            const tour = createTemporaryObject(tourComponent, root);
            tryCompare(tour.frame, "visible", true);
            const field = list.tourAnchors.search;
            tryVerify(() => Math.abs(tour.frame.y + tour.frame.gap - field.mapToItem(root, 0, 0).y) < 1);

            row.push(createTemporaryObject(detailsPage, root));
            tryCompare(tour, "step", "read");
            compare(tour.option, "a.enable");
            row.pop();
            tryCompare(tour, "step", "find");
        }

        function test_saveOnlyIsAnAnchorToo(): void {
            const page = opened(changesPage, changes);
            const key = Steps.anchor("apply", {
                system: {
                    capabilities: {
                        apply: ["save"]
                    }
                }
            });
            compare(Steps.spot([page], key).anchor.text, "Save Only");
        }

        function test_anActionInTheMenuHasNoButton(): void {
            const page = opened(changesPage, changes);
            const anchor = page.tourAnchors.preview;
            tryVerify(() => Steps.buttonOf(page.globalToolBarItem, anchor) !== null);
            root.width = 200;
            tryVerify(() => Steps.buttonOf(page.globalToolBarItem, anchor) === null);
        }

        name: "TourAnchors"
        when: windowShown
    }
}
