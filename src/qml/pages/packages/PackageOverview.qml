pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../customise"

// What stays on every tab of a package.
ColumnLayout {
    id: overview

    required property var details
    readonly property bool customising: overview.details.tab === "customise"

    spacing: Kirigami.Units.largeSpacing

    PackageHeader {
        Layout.fillWidth: true
        details: overview.details
    }

    // Above all that comes and goes, so a click on a tab does not move the tabs.
    ViewTabs {
        objectName: "packageTabs"
        Layout.fillWidth: true
        current: overview.details.tab
        hidden: overview.details.info.installed === true || overview.details.tab === "why" ? [] : ["why"]
        views: [
            {
                name: "about",
                title: qsTr("About"),
                icon: "view-list-details"
            },
            {
                name: "customise",
                title: qsTr("Customise"),
                icon: "configure"
            },
            {
                name: "why",
                title: qsTr("Why Here?"),
                icon: "drive-harddisk"
            }
        ]

        onPicked: name => overview.details.tab = name
    }

    // The Customise tab has its own actions, and always applies to the whole system.
    PackageScope {
        shown: !overview.customising || overview.details.specialisation.length > 0
        specialisationsAllowed: overview.details.app.systemModel.capabilities.specialisations
        users: overview.details.packages.users
        changes: overview.details.changes
        place: overview.details.specialisation

        onPicked: place => overview.details.specialisation = place
    }

    PackageAdvice {
        details: overview.details
    }

    CaughtUpNotice {
        app: overview.details.app
        attr: overview.details.attr
    }

    PackageActions {
        Layout.fillWidth: true
        visible: !overview.customising
        details: overview.details
    }

    InlineMessage {
        Layout.fillWidth: true
        visible: overview.details.trying
        type: Kirigami.MessageType.Information
        text: Helpers.richText(qsTr("Fetching %1 from your system's nixpkgs to try it. It starts by itself when ready. Progress and the result are in the Console.").arg(overview.details.attr))

        // The built-in close button writes `visible` and ends its binding.
        actions: [
            Kirigami.Action {
                text: qsTr("Dismiss")
                icon.name: "dialog-close"
                displayHint: Kirigami.DisplayHint.IconOnly

                onTriggered: overview.details.trying = false
            }
        ]
    }

    InlineMessage {
        Layout.fillWidth: true
        objectName: "packageSetNote"
        visible: !overview.details.appInfo.name && overview.details.attr.indexOf(".") >= 0 && overview.details.pkgState === ""
        type: Kirigami.MessageType.Information
        text: Helpers.richText(qsTr("This comes from the package set %1. Libraries from sets usually go into an environment (for example python3.withPackages) rather than directly into the system packages.").arg(overview.details.attr.split(".")[0]))
    }

    InlineMessage {
        Layout.fillWidth: true
        visible: overview.details.stageError.length > 0
        type: Kirigami.MessageType.Error
        text: Helpers.richText(overview.details.stageError)
    }
}
