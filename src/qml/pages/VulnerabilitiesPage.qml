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
            // The empty page offers the first check itself.
            visible: page.scanned || page.vulnerabilities.scanning
            text: page.vulnerabilities.scanning ? qsTr("Cancel") : qsTr("Check for Vulnerabilities")
            icon.name: page.vulnerabilities.scanning ? "process-stop" : "tools-report-bug"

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

            CheckBox {
                objectName: "onlyHigh"
                text: qsTr("Only high and critical")
                checked: page.onlyHigh

                onToggled: page.onlyHigh = checked
            }

            CheckBox {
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
            text: {
                const packages = page.found.rows.length === 1 ? qsTr("1 package") : qsTr("%1 packages").arg(Helpers.count(page.found.rows.length));
                const findings = page.found.findings === 1 ? qsTr("1 vulnerability") : qsTr("%1 vulnerabilities").arg(Helpers.count(page.found.findings));
                return qsTr("Checked %1 · %2 · %3").arg(Helpers.formatDate(page.vulnerabilities.scanned_at)).arg(packages).arg(findings);
            }
        }

        InlineMessage {
            objectName: "vulnerabilityOutdated"
            Layout.fillWidth: true
            visible: page.vulnerabilities.outdated && !page.vulnerabilities.scanning
            type: Kirigami.MessageType.Information
            text: page.ownHome ? qsTr("Your home changed since this check.") : qsTr("The system changed since this check.")
        }

        InlineMessage {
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

    PageLoad {
        owner: page
        // The list is about the running system, but another target drops it.
        basis: page.app.systemModel.target_ready ? "ready" : ""

        onLoad: page.vulnerabilities.load()
    }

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
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 40)
            visible: list.count === 0
            busy: page.vulnerabilities.scanning
            icon.name: {
                if (page.vulnerabilities.scanning)
                    return "";

                if (page.scanned)
                    return page.query.length > 0 || page.onlyHigh ? "search" : "dialog-ok-apply";

                return page.vulnerabilities.error.length > 0 ? "data-error" : "tools-report-bug";
            }
            text: {
                if (page.vulnerabilities.scanning)
                    return page.ownHome ? qsTr("Checking your home…") : qsTr("Checking the running system…");

                if (page.scanned)
                    return page.query.length > 0 || page.onlyHigh ? qsTr("No matches") : qsTr("Nothing found");

                return page.vulnerabilities.error.length > 0 ? qsTr("The check failed") : qsTr("Not checked yet");
            }
            explanation: {
                if (page.scanned)
                    return "";

                if (page.vulnerabilities.error.length > 0)
                    return Helpers.richText(page.vulnerabilities.error);

                return page.ownHome ? qsTr("vulnix compares the packages of your home with the public list of known vulnerabilities (CVEs). The list is downloaded from nvd.nist.gov, so the first check can take several minutes.") : qsTr("vulnix compares the packages of the running system with the public list of known vulnerabilities (CVEs). The list is downloaded from nvd.nist.gov, so the first check can take several minutes.");
            }

            helpfulAction: Kirigami.Action {
                enabled: !page.scanned && !page.vulnerabilities.scanning
                text: qsTr("Check for Vulnerabilities")
                icon.name: "tools-report-bug"

                onTriggered: page.vulnerabilities.scan()
            }
        }
    }
}
