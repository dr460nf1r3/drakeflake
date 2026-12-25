pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "vulnerabilities"

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property bool ownHome: page.app.systemModel.capabilities.whole_system === false
    readonly property bool targetReady: page.app.systemModel.target_ready
    readonly property var vulnerabilities: page.app.vulnerabilityModel
    readonly property bool scanned: page.vulnerabilities.scanned_at > 0
    property string query: ""
    property bool onlyHigh: false
    property bool withHidden: false
    property string openKey: ""
    readonly property var found: {
        void page.vulnerabilities.scanned_at;
        return page.vulnerabilities.search(page.query, page.onlyHigh, page.withHidden);
    }

    function focusSearch(): void {
        searchField.forceActiveFocus();
    }

    // Enter on a button inside the row arrives here too.
    function toggleCurrent(): void {
        const row = list.currentItem as Controls.ItemDelegate;

        if (row?.activeFocus)
            row.clicked();
    }

    title: qsTr("Vulnerabilities")

    actions: [
        Kirigami.Action {
            objectName: "scanAction"
            text: page.vulnerabilities.scanning ? qsTr("Cancel") : qsTr("Scan Now")
            icon.name: page.vulnerabilities.scanning ? "process-stop" : "view-refresh"

            onTriggered: {
                if (page.vulnerabilities.scanning)
                    page.vulnerabilities.cancel();
                else
                    page.vulnerabilities.scan();
            }
        }
    ]
    header: SearchHeader {
        clear: page.app.vibrancy
        visible: page.scanned

        DebouncedSearchField {
            id: searchField

            objectName: "vulnerabilitySearch"
            Layout.fillWidth: true
            placeholderText: qsTr("Search packages and CVE numbers")

            onQueryCommitted: query => page.query = query
        }

        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Controls.CheckBox {
                objectName: "onlyHigh"
                text: qsTr("Only high and critical")
                checked: page.onlyHigh

                onToggled: page.onlyHigh = checked
            }

            Controls.CheckBox {
                objectName: "withHidden"
                text: qsTr("Show hidden (%1)").arg(page.found.hidden)
                checked: page.withHidden

                onToggled: page.withHidden = checked
            }
        }

        Controls.Label {
            objectName: "vulnerabilitySummary"
            Layout.fillWidth: true
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: qsTr("Scanned %1 · packages: %2 · vulnerabilities: %3").arg(Helpers.formatDate(page.vulnerabilities.scanned_at)).arg(page.found.rows.length).arg(page.found.findings)
        }

        Kirigami.InlineMessage {
            objectName: "vulnerabilityOutdated"
            Layout.fillWidth: true
            visible: page.vulnerabilities.outdated && !page.vulnerabilities.scanning
            type: Kirigami.MessageType.Information
            text: page.ownHome ? qsTr("Your home changed since this scan.") : qsTr("The system changed since this scan.")
        }

        Kirigami.InlineMessage {
            objectName: "vulnerabilityError"
            Layout.fillWidth: true
            visible: page.vulnerabilities.error.length > 0
            type: Kirigami.MessageType.Warning
            text: Helpers.richText(page.vulnerabilities.error)

            // The built-in close button writes `visible` and ends its binding.
            actions: [
                Kirigami.Action {
                    text: qsTr("Dismiss")
                    icon.name: "dialog-close"
                    displayHint: Kirigami.DisplayHint.IconOnly

                    onTriggered: page.vulnerabilities.dismiss_error()
                }
            ]
        }
    }

    // Later, since the drop of the old target can still wait in the mailbox of the model.
    onTargetReadyChanged: {
        if (page.targetReady)
            Qt.callLater(page.vulnerabilities.load);
    }

    // A rebuild changes the system while another page is open.
    onVisibleChanged: {
        if (page.visible)
            page.vulnerabilities.load();
    }
    Component.onCompleted: page.vulnerabilities.load()

    ListView {
        id: list

        objectName: "vulnerabilityList"
        model: page.found.rows
        currentIndex: -1

        delegate: VulnerabilityRow {
            id: row

            open: page.openKey === row.modelData.key

            onClicked: page.openKey = row.open ? "" : row.modelData.key
            onLinkRequested: cve => page.app.openExternal("https://nvd.nist.gov/vuln/detail/" + cve)
            onHideRequested: (cve, hide) => page.vulnerabilities.set_hidden(row.modelData.name, cve, hide)
            onReasonsRequested: {
                page.app.showSection("installed");
                page.app.sectionPages.installed.searchFor(row.modelData.name);
            }
        }

        Keys.onReturnPressed: page.toggleCurrent()
        Keys.onEnterPressed: page.toggleCurrent()

        ClearSelection {
            view: list
        }

        LoadingMessage {
            objectName: "vulnerabilityPlaceholder"
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            visible: list.count === 0
            busy: page.vulnerabilities.scanning
            icon.name: page.vulnerabilities.scanning ? "" : !page.scanned && page.vulnerabilities.error.length > 0 ? "data-error" : "tools-report-bug"
            text: {
                if (page.vulnerabilities.scanning)
                    return page.ownHome ? qsTr("Scanning your home…") : qsTr("Scanning the running system…");

                if (page.scanned)
                    return page.query.length > 0 || page.onlyHigh ? qsTr("No matches") : qsTr("Nothing found");

                return page.vulnerabilities.error.length > 0 ? qsTr("The scan failed") : qsTr("Not scanned yet");
            }
            explanation: {
                if (page.scanned)
                    return "";

                if (page.vulnerabilities.error.length > 0)
                    return Helpers.richText(page.vulnerabilities.error);

                return page.ownHome ? qsTr("vulnix compares the packages of your home with the public list of known vulnerabilities (CVEs). The list is downloaded from nvd.nist.gov, so the first scan can take several minutes.") : qsTr("vulnix compares the packages of the running system with the public list of known vulnerabilities (CVEs). The list is downloaded from nvd.nist.gov, so the first scan can take several minutes.");
            }
        }
    }
}
