pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../packages/lists.js" as Lists

// A ScrollablePage shows only one Flickable child, and the matches keep the place in the tree.
Kirigami.Page {
    id: page

    required property var app
    readonly property bool isDependencies: true
    readonly property var dependencies: page.app.dependenciesModel
    readonly property var installed: page.app.installedModel
    readonly property bool down: page.dependencies.way !== "users"
    property string query: ""
    property string error: ""
    readonly property var found: {
        void page.dependencies.revision;
        return page.query.length > 0 ? page.dependencies.search(page.query) : null;
    }

    function reset(): void {
        search.text = "";
        page.query = "";
        page.error = "";
        tree.currentIndex = -1;
        tree.positionViewAtBeginning();
    }

    function focusSearch(): void {
        search.forceActiveFocus();
    }

    function goTo(row: int): void {
        tree.currentIndex = row;
        tree.positionViewAtIndex(row, ListView.Contain);
    }

    function leadTo(path: string): void {
        const row = page.dependencies.lead_to(path);
        page.reset();
        page.goTo(row);
    }

    function showLog(path: string): void {
        page.error = page.installed.show_build_log(path);

        if (page.error.length === 0)
            page.app.showSection("log");
    }

    title: page.dependencies.of_staged ? qsTr("Dependencies in the New System") : qsTr("Dependencies")
    padding: 0
    Kirigami.Theme.inherit: false
    Kirigami.Theme.colorSet: Kirigami.Theme.View

    actions: [
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]
    header: SearchHeader {
        clear: page.app.vibrancy

        DebouncedSearchField {
            id: search

            objectName: "dependencySearch"
            Layout.fillWidth: true
            placeholderText: qsTr("Search in this tree")

            onQueryCommitted: query => page.query = query.trim()
        }

        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            FilterPicker {
                id: direction

                objectName: "dependencyDirection"
                currentValue: page.down ? "needs" : "users"
                options: [
                    {
                        label: qsTr("Needed by"),
                        value: "users"
                    },
                    {
                        label: qsTr("Needs"),
                        value: "needs"
                    }
                ]
                purpose: qsTr("Direction")

                onPicked: value => {
                    page.dependencies.show_way(value);
                    page.reset();
                }
            }

            Controls.CheckBox {
                objectName: "dependencyKept"
                height: direction.height
                visible: page.down
                text: qsTr("Only what nothing else needs")
                checked: page.dependencies.way === "kept"

                onToggled: {
                    page.dependencies.show_way(checked ? "kept" : "needs");
                    page.reset();
                }
            }
        }

        Controls.Label {
            objectName: "dependencyNote"
            Layout.fillWidth: true
            visible: page.dependencies.status === "ready"
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            wrapMode: Text.Wrap
            text: {
                switch (page.dependencies.way) {
                case "users":
                    return qsTr("Each row needs the row above it: one of its files holds the path. That says that it can use it, not that it does.");
                case "needs":
                    return qsTr("Each row is needed by the row above it. The sizes do not add up, because other packages can need the same row.");
                default:
                    return qsTr("Each row goes away with the row above it. Together with the package itself, the rows add up to what it frees.");
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            visible: page.dependencies.target.length > 0
            spacing: Kirigami.Units.largeSpacing

            Controls.Label {
                objectName: "dependencyTarget"
                Layout.fillWidth: true
                Layout.maximumWidth: Math.ceil(implicitWidth)
                textFormat: Text.PlainText
                elide: Text.ElideRight
                text: Helpers.fill(qsTr("Only the ways to %1"), page.dependencies.target)
            }

            LabelButton {
                objectName: "dependencyShowAll"
                text: qsTr("Show All")
                icon.name: "edit-clear"

                onClicked: page.dependencies.show_all()
            }

            Item {
                Layout.fillWidth: true
            }
        }

        ErrorMessage {
            objectName: "dependencyError"
            Layout.fillWidth: true
            problem: page.error
        }
    }

    PageLoad {
        owner: page
        basis: page.dependencies.of_staged ? "staged" : ""

        onLoad: {
            if (!page.dependencies.of_staged)
                page.installed.load();
        }
    }

    Clipboard {
        id: clipboard
    }

    Controls.ScrollView {
        anchors.fill: parent
        visible: page.query.length === 0

        ListView {
            id: tree

            objectName: "dependencyTree"
            clip: true
            model: page.dependencies
            currentIndex: -1
            activeFocusOnTab: true
            Accessible.role: Accessible.Tree
            Accessible.name: page.title

            delegate: DependencyRow {
                id: row

                uses: {
                    void page.dependencies.revision;
                    return row.current && !row.isRest ? page.dependencies.uses(row.path) : null;
                }
                // The list of the selected system, which can be another one than this machine.
                removable: {
                    void page.app.packageModel.revision;
                    return row.uses !== null && row.uses.listed && Lists.isKnown(page.app.packageModel, row.name);
                }
                known: {
                    void page.app.packageModel.revision;
                    return row.uses !== null && page.app.packageModel.details(row.name).known === true;
                }
                busy: page.app.systemModel.running

                onToggled: {
                    tree.currentIndex = row.index;
                    page.dependencies.toggle(row.index);
                }
                onStartRequested: {
                    page.dependencies.start_here(row.path);
                    page.reset();
                }
                onFirstRequested: page.goTo(page.dependencies.first_of(row.path))
                onEvidenceRequested: page.dependencies.find_evidence(row.index)
                onEvidenceCancelled: page.dependencies.cancel_evidence()
                onCopyRequested: clipboard.copyText(row.path)
                onOptionRequested: page.app.showOption(row.uses.option)
                onRemoveRequested: Lists.remove(page.app, row.name)
                onDetailsRequested: page.app.showPackage(row.name)
                onLogRequested: page.showLog(row.path)
            }

            ClearSelection {
                view: tree
            }
        }
    }

    Controls.ScrollView {
        anchors.fill: parent
        visible: page.query.length > 0

        ListView {
            id: matches

            objectName: "dependencyMatches"
            clip: true
            model: page.found ? page.found.rows : []
            currentIndex: -1
            activeFocusOnTab: true

            header: ListHeader {
                Controls.Label {
                    objectName: "dependencyMatchCount"
                    Layout.fillWidth: true
                    visible: matches.count > 0
                    padding: Kirigami.Units.largeSpacing
                    opacity: 0.75
                    text: page.found && page.found.matches > matches.count ? qsTr("%1 matches, the first %2 are listed").arg(Helpers.count(page.found.matches)).arg(matches.count) : Helpers.matches(matches.count)
                }
            }
            delegate: DependencyMatch {
                onClicked: page.leadTo(modelData.path)
            }

            ClearSelection {
                view: matches
            }

            Kirigami.PlaceholderMessage {
                objectName: "dependencyNoMatch"
                anchors.centerIn: parent
                width: parent.width - Kirigami.Units.gridUnit * 4
                visible: matches.count === 0
                text: qsTr("No matches")
                explanation: page.down ? qsTr("Nothing below this package has such a name.") : qsTr("Nothing that needs this package has such a name.")
            }
        }
    }

    LoadingMessage {
        objectName: "dependencyPlaceholder"
        anchors.centerIn: parent
        width: parent.width - Kirigami.Units.gridUnit * 4
        visible: page.dependencies.status !== "ready"
        busy: page.dependencies.status === "waiting" && page.installed.error.length === 0
        icon.name: busy ? "" : "package"
        text: {
            switch (page.dependencies.status) {
            case "waiting":
                return busy ? qsTr("Reading the running system…") : qsTr("Cannot read the running system");
            case "unchecked":
                return qsTr("The new system is not known");
            default:
                return qsTr("Not found under this name");
            }
        }
        explanation: {
            switch (page.dependencies.status) {
            case "waiting":
                return Helpers.richText(page.installed.error);
            case "unchecked":
                return qsTr("Click “Check Impact…” on the page with your changes. It builds the system without activating it.");
            default:
                return Helpers.fill(qsTr("This system has no package with the name %1. It can have another name in the store."), Helpers.richText(page.dependencies.wanted));
            }
        }

        helpfulAction: Kirigami.Action {
            enabled: page.dependencies.status === "missing" && !page.dependencies.of_staged
            text: qsTr("Search in Installed")
            icon.name: "search"

            onTriggered: {
                const name = page.dependencies.wanted;
                page.app.showSection("installed");
                page.app.sectionPages.installed.searchFor(name);
            }
        }
    }
}
