pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "customise"
import "installed/dependencies.js" as Dependencies
import "packages"
import "packages/places.js" as Places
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
    readonly property var appInfo: page.appId.length > 0 && page.app.catalogModel.app(page.attr, page.appId) || {}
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

    function stage(add: bool): void {
        page.stageError = page.changes.stage_package_in(page.attr, add, page.specialisation);
    }

    function requestDetails(): void {
        if (page.attr.length > 0)
            page.packages.request_details(page.attr);
    }

    title: page.appInfo.name || page.attr

    actions: [
        Kirigami.Action {
            text: qsTr("Homepage")
            icon.name: "internet-services"
            visible: page.homepage.length > 0

            onTriggered: page.app.openExternal(page.homepage)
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
    }
    Component.onCompleted: Qt.callLater(page.requestDetails)

    PinSheet {
        id: pinSheet

        pins: page.app.pinsModel
        darwin: page.app.systemModel.kind === "darwin" || (page.app.systemModel.kind === "home" && page.app.macos)
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            AppIcon {
                themeName: page.appInfo.theme_icon || ""
                source: page.appInfo.icon || ""
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                Kirigami.Heading {
                    objectName: "appHeading"
                    Layout.fillWidth: true
                    visible: text.length > 0
                    level: 2
                    text: page.appInfo.name || ""
                    textFormat: Text.PlainText
                    wrapMode: Text.Wrap
                }

                Controls.Label {
                    Layout.fillWidth: true
                    text: page.attr
                    textFormat: Text.PlainText
                    wrapMode: Text.WrapAnywhere

                    font {
                        family: Kirigami.Theme.fixedWidthFont.family
                        bold: true
                        pointSize: Kirigami.Theme.defaultFont.pointSize * 1.2
                    }
                }

                Controls.Label {
                    Layout.fillWidth: true
                    visible: text.length > 0
                    text: page.meta.version || (page.info.summary ? page.info.summary.version : "")
                    textFormat: Text.PlainText
                    opacity: 0.75
                }
            }
        }

        PackageTags {
            Layout.fillWidth: true
            visible: true
            installed: page.info.installed === true
            pkgState: page.pkgState
            changes: page.changes
            attr: page.attr

            Tag {
                objectName: "packageSource"
                visible: page.source.length > 0
                text: qsTr("from %1").arg(page.source)
                tone: "warning"
            }

            Repeater {
                model: page.scopes.filter(scope => scope.name !== page.specialisation)

                delegate: Tag {
                    required property var modelData

                    objectName: "packageScope"
                    text: Places.tagLabel(modelData.name, modelData.state === "remove")
                    tone: "info"
                }
            }

            Tag {
                visible: page.meta.unfree === true
                text: qsTr("unfree")
                tone: "warning"
            }

            Tag {
                visible: page.meta.broken === true
                text: qsTr("marked broken")
                tone: "negative"
            }
        }

        Controls.Label {
            Layout.fillWidth: true
            text: page.appInfo.summary || page.meta.description || (page.info.summary ? page.info.summary.description : "")
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
        }

        PackageScope {
            specialisationsAllowed: page.app.systemModel.capabilities.specialisations
            users: page.packages.users
            changes: page.changes
            place: page.specialisation

            onPicked: place => page.specialisation = place
        }

        PackageAdvice {
            details: page
        }

        CaughtUpNotice {
            app: page.app
            attr: page.attr
        }

        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            LabelButton {
                objectName: "addPackage"
                visible: page.pkgState === "" && !Places.isInstalled(page.info, page.specialisation)
                text: Places.addLabel(page.specialisation, page.app.systemModel.capabilities.whole_system)
                icon.name: "list-add"
                highlighted: true

                onClicked: page.stage(true)
            }

            LabelButton {
                visible: page.pkgState === "managed"
                text: Places.removeLabel(page.specialisation, page.app.systemModel.capabilities.whole_system)
                icon.name: "list-remove"

                onClicked: page.stage(false)
            }

            MoveButtons {
                details: page
            }

            OwnListButtons {
                details: page
            }

            LabelButton {
                objectName: "undoPackage"
                visible: page.pkgState === "add" || page.pkgState === "remove"
                text: qsTr("Undo")
                icon.name: "edit-undo"

                onClicked: page.changes.unstage(Places.changeKey(page.attr, page.specialisation))
            }

            LabelButton {
                objectName: "normalPackage"
                visible: page.source.length > 0 && page.pkgState === "managed"
                text: qsTr("Switch to the Normal Package")
                icon.name: "edit-undo"

                onClicked: page.stage(true)
            }

            CustomiseButton {
                details: page
            }

            LabelButton {
                objectName: "otherChannel"
                enabled: page.specialisation.length === 0
                text: qsTr("Take From Another Channel…")
                icon.name: "vcs-merge-request"

                onClicked: pinSheet.showPackage(page.attr)
            }

            LabelButton {
                id: tryButton

                visible: !!page.meta.mainProgram
                text: qsTr("Try It")
                icon.name: "media-playback-start"
                Controls.ToolTip.visible: tryButton.hovered || tryButton.visualFocus
                Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
                Controls.ToolTip.text: qsTr("Run it without installing: apps open as a window, command-line tools in a terminal with the package available")

                onClicked: {
                    page.stageError = page.packages.try_package(page.attr);
                    page.trying = page.stageError.length === 0;
                }
            }

            LabelButton {
                objectName: "whyInstalled"
                visible: page.info.installed === true
                text: qsTr("Why is it here?")
                icon.name: "drive-harddisk"

                onClicked: Dependencies.showInstalled(page.app, page.attr.split(".").pop())
            }

            Controls.Label {
                visible: page.pkgState === "" && Places.isInstalled(page.info, page.specialisation)
                text: qsTr("Installed by your configuration")
                opacity: 0.75
            }
        }

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.trying
            type: Kirigami.MessageType.Information
            text: Helpers.richText(qsTr("Fetching %1 from your system's nixpkgs to try it. It starts by itself when ready. Progress and the result are in the Console.").arg(page.attr))

            // The built-in close button writes `visible` and ends its binding.
            actions: [
                Kirigami.Action {
                    text: qsTr("Dismiss")
                    icon.name: "dialog-close"
                    displayHint: Kirigami.DisplayHint.IconOnly

                    onTriggered: page.trying = false
                }
            ]
        }

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            objectName: "packageSetNote"
            visible: page.appId === "" && page.attr.indexOf(".") >= 0 && page.pkgState === ""
            type: Kirigami.MessageType.Information
            text: Helpers.richText(qsTr("This comes from the package set %1. Libraries from sets usually go into an environment (for example python3.withPackages) rather than directly into the system packages.").arg(page.attr.split(".")[0]))
        }

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.stageError.length > 0
            type: Kirigami.MessageType.Error
            text: Helpers.richText(page.stageError)
        }

        RowLayout {
            id: loadingRow

            Layout.fillWidth: true
            visible: page.info.state === "loading" || page.info.state === "unknown"

            Controls.BusyIndicator {
                running: loadingRow.visible
                Layout.preferredWidth: Kirigami.Units.iconSizes.sizeForLabels
                Layout.preferredHeight: Kirigami.Units.iconSizes.sizeForLabels
            }

            Controls.Label {
                text: qsTr("Reading package details…")
                opacity: 0.75
            }
        }

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.info.state === "error"
            type: Kirigami.MessageType.Warning
            text: Helpers.richText(page.info.error || "")
        }

        SectionHeading {
            visible: appDescription.visible || longDescription.visible
            text: qsTr("About")
        }

        Controls.Label {
            id: appDescription

            objectName: "appDescription"
            Layout.fillWidth: true
            visible: appDescription.text.length > 0
            text: page.appInfo.description || ""
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
        }

        Controls.Label {
            id: longDescription

            Layout.fillWidth: true
            visible: !!page.meta.longDescription && !appDescription.visible
            text: page.app.docText(page.meta.longDescription || "")
            textFormat: Text.MarkdownText
            wrapMode: Text.Wrap

            onLinkActivated: link => page.app.openExternal(link)
        }

        PackageFacts {
            Layout.fillWidth: true
            visible: page.info.state === "ready"
            app: page.app
            meta: page.meta
        }
    }
}
