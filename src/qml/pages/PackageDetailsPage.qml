pragma ComponentBehavior: Bound

import QtQml.Models
import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "customise"
import "installed"
import "packages"
import "pins"
import "pins/sources.js" as Sources

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var packages: page.app.packageModel
    readonly property var changes: page.app.changeModel
    readonly property bool isPackageDetails: true
    property string attr: ""
    // Set when the page shows an app of the catalog.
    property string appId: ""
    // `about`, `customise` or `why`.
    property string tab: "about"
    readonly property var appInfo: {
        void page.app.catalogModel?.revision;
        return page.app.catalogModel?.app(page.attr, page.appId) || {};
    }
    readonly property string homepage: page.meta.homepage || page.appInfo.homepage || ""
    property string stageError: ""
    property bool trying: false
    readonly property var info: {
        void page.packages.revision;

        return page.packages.details(page.attr);
    }
    readonly property var meta: page.info.meta || {}
    property string specialisation: ""
    readonly property var scopes: {
        void page.changes.revision;
        return page.changes.package_states(page.attr).filter(scope => scope.state.length > 0);
    }
    readonly property string pkgState: {
        void page.changes.revision;
        if (page.specialisation.length > 0)
            return page.scopes.find(scope => scope.name === page.specialisation)?.state ?? "";
        return page.changes.package_state(page.attr);
    }
    // Only the configuration itself takes packages from another source.
    readonly property string source: {
        void page.changes.revision;
        return page.specialisation.length > 0 ? "" : Sources.labelOf(page.changes.source_list(), page.attr);
    }
    readonly property alias pinSheet: pinSheet
    readonly property alias argumentSheet: argumentSheet
    readonly property bool customises: page.tab === "customise" && page.customising.isOpen && page.customising.refusal.length === 0
    readonly property CustomiseSession customising: CustomiseSession {
        app: page.app
        attr: page.attr
        source: page.source
        place: page.specialisation
        shown: page.tab === "customise"

        onEditRequested: name => argumentSheet.show(name)
        onUnwrappedRequested: attr => {
            page.appId = "";
            page.attr = attr;
        }
    }
    // The package that the tree is about.
    property string traced: ""
    readonly property DependencyTree trace: DependencyTree {
        app: page.app
        view: list

        onCleared: {
            if (list.contentY > 0)
                list.positionViewAtBeginning();
        }
    }
    readonly property DelegateModel ways: DelegateModel {
        model: page.app.dependenciesModel

        delegate: DependencyTreeRow {
            tree: page.trace
        }
    }
    readonly property DelegateModel matches: DelegateModel {
        model: page.trace.found?.rows ?? []

        delegate: DependencyMatch {
            onClicked: page.trace.leadTo(modelData.path)
        }
    }

    function stage(add: bool): void {
        page.stageError = page.changes.stage_package_in(page.attr, add, page.specialisation);
    }

    function tryPackage(): void {
        page.stageError = page.packages.try_package(page.attr);
        page.trying = page.stageError.length === 0;
    }

    function requestDetails(): void {
        if (page.attr.length > 0)
            page.packages.request_details(page.attr);
    }

    // A package of the system is known by its own name, which can be a part of the attribute.
    function followTree(): void {
        if (page.tab !== "why" || page.traced === page.attr)
            return;

        page.traced = page.attr;
        page.app.dependenciesModel.begin_named(page.attr.split(".").pop(), "", false);
        page.trace.reset();
    }

    title: page.appInfo.name || page.attr

    actions: [
        Kirigami.Action {
            objectName: "customiseStage"
            visible: page.customises
            text: qsTr("Stage")
            icon.name: "list-add"
            enabled: page.customising.complete && page.customising.idle && page.customising.changed
            tooltip: page.customising.changed ? qsTr("Check the package and add it to the changes") : page.customising.draft.customised === true ? qsTr("Nothing was changed since the last Stage") : qsTr("Change something about the package first")

            onTriggered: page.customising.customise.stage()
        },
        Kirigami.Action {
            objectName: "customiseCheck"
            visible: page.customises
            text: page.customising.idle ? qsTr("Check Package") : qsTr("Cancel Check")
            icon.name: page.customising.idle ? "dialog-ok" : "process-stop"
            enabled: page.customising.info !== null && (!page.customising.idle || page.customising.canCheck)
            tooltip: qsTr("Let Nix evaluate the package without building it")

            onTriggered: page.customising.checkOrCancel()
        },
        Kirigami.Action {
            objectName: "customiseTest"
            visible: page.customises && page.app.systemModel.capabilities.native
            text: qsTr("Test Build")
            icon.name: "run-build"
            enabled: page.customising.canCheck && !page.app.systemModel.running
            tooltip: qsTr("Build only this package on this machine")

            onTriggered: page.customising.testBuild()
        },
        Kirigami.Action {
            objectName: "customiseRemove"
            visible: page.customises && page.customising.draft.customised === true
            text: qsTr("Remove Customisation")
            icon.name: "edit-delete"
            enabled: page.customising.idle
            displayHint: Kirigami.DisplayHint.AlwaysHide

            onTriggered: page.customising.remove()
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]

    // Deferred: `attr` is assigned while the page is still being created.
    onAttrChanged: {
        page.stageError = "";
        page.trying = false;
        page.specialisation = "";
        Qt.callLater(page.requestDetails);
        Qt.callLater(page.followTree);
    }
    onTabChanged: Qt.callLater(page.followTree)
    Component.onCompleted: Qt.callLater(page.requestDetails)

    ArgumentSheet {
        id: argumentSheet

        customise: page.customising.customise
        packages: page.packages
    }

    PinSheet {
        id: pinSheet

        pins: page.app.pinsModel
        darwin: page.app.systemModel.kind === "darwin" || (page.app.systemModel.kind === "home" && page.app.macos)
    }

    ListView {
        id: list

        objectName: "packageDetails"
        currentIndex: -1
        activeFocusOnTab: page.tab === "why"
        model: {
            switch (page.tab) {
            case "customise":
                return page.customises && page.customising.view === "arguments" ? page.customising.rows : null;
            case "why":
                return page.trace.query.length > 0 ? page.matches : page.ways;
            default:
                return null;
            }
        }

        header: ListHeader {
            Controls.Control {
                Layout.fillWidth: true
                padding: Kirigami.Units.largeSpacing

                contentItem: ColumnLayout {
                    spacing: Kirigami.Units.largeSpacing

                    PackageOverview {
                        Layout.fillWidth: true
                        details: page
                    }

                    AboutPackage {
                        Layout.fillWidth: true
                        visible: page.tab === "about"
                        details: page
                    }

                    InlineMessage {
                        objectName: "customiseRefusal"
                        Layout.fillWidth: true
                        visible: page.tab === "customise" && page.customising.refusal.length > 0
                        type: Kirigami.MessageType.Information
                        text: Helpers.richText(page.customising.refusal)
                    }

                    Loader {
                        Layout.fillWidth: true
                        active: page.customising.isOpen
                        visible: page.customises

                        sourceComponent: CustomiseView {
                            session: page.customising

                            onChannelRequested: pinSheet.showPackage(page.attr)
                            onPullRequested: number => {
                                pinSheet.showPull({
                                    number: number,
                                    state: ""
                                });
                                pinSheet.setAttr(page.attr);
                            }
                        }
                    }

                    Loader {
                        Layout.fillWidth: true
                        active: page.traced.length > 0
                        visible: page.tab === "why"

                        sourceComponent: PackageWays {
                            tree: page.trace
                        }
                    }
                }
            }
        }

        ClearSelection {
            view: list
            rows: (list.model as DelegateModel)?.model ?? null
        }
    }
}
