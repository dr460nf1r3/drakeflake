pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers
import "functions/names.js" as Names
import "functiondetails"

Kirigami.ScrollablePage {
    id: page

    required property var app
    readonly property var functions: page.app.functionModel
    readonly property bool isFunctionDetails: true
    property string path: ""
    readonly property var info: {
        void page.functions.revision;
        return page.functions.details(page.path);
    }
    readonly property var aliases: page.info.aliases || []
    readonly property var args: page.info.args || []

    function openLink(link: string): void {
        const target = Names.linkedFunction(Helpers.unescapeHtml(link));

        if (target.length > 0)
            page.app.showFunction(target);
        else
            page.app.openExternal(link);
    }

    title: page.path
    padding: Kirigami.Units.largeSpacing

    actions: [
        Kirigami.Action {
            text: qsTr("Copy Name")
            icon.name: "edit-copy"
            displayHint: Kirigami.DisplayHint.IconOnly
            tooltip: qsTr("Copy the function name")

            onTriggered: clipboard.copyText(page.path)
        },
        Kirigami.Action {
            text: qsTr("Manual")
            icon.name: "help-contents"
            visible: (page.info.manual || "").length > 0
            tooltip: qsTr("Open this function in the online manual")

            onTriggered: page.app.openExternal(page.info.manual)
        },
        Kirigami.Action {
            text: qsTr("Close")
            icon.name: "dialog-close"
            displayHint: Kirigami.DisplayHint.IconOnly

            onTriggered: page.app.pageStack.removePage(page)
        }
    ]

    onPathChanged: page.flickable.contentY = page.flickable.originY

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Clipboard {
            id: clipboard
        }

        PageName {
            objectName: "fullName"
            Layout.fillWidth: true
            owner: page
            taken: Kirigami.Units.gridUnit * 14
        }

        Kirigami.PlaceholderMessage {
            Layout.fillWidth: true
            Layout.maximumWidth: Kirigami.Units.gridUnit * 40
            Layout.alignment: Qt.AlignHCenter
            visible: page.info.known !== true
            icon.name: "search"
            text: qsTr("No function %1 in the index").arg(page.path)
        }

        Flow {
            Layout.fillWidth: true
            visible: page.info.known === true
            spacing: Kirigami.Units.smallSpacing

            Tag {
                visible: page.info.builtin === true
                text: qsTr("built into Nix")
                tone: "info"
            }

            Tag {
                visible: (page.info.experimental || "").length > 0
                text: qsTr("experimental: %1").arg(page.info.experimental)
                tone: "warning"
            }

            Tag {
                visible: page.info.impure === true
                text: qsTr("impure evaluation only")
                tone: "warning"
            }

            Tag {
                visible: !!page.info.takes
                text: qsTr("takes: %1").arg(Names.kindLabel(page.info.takes || ""))
            }

            Tag {
                visible: !!page.info.returns
                text: qsTr("returns: %1").arg(Names.kindLabel(page.info.returns || ""))
            }
        }

        CodeBlock {
            objectName: "functionSignature"
            Layout.fillWidth: true
            visible: (page.info.signature || "").length > 0
            text: page.info.signature || ""
            highlightNix: false
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: page.args.length > 0
            text: qsTr("Arguments: %1").arg(page.args.join(", "))
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            font.family: Kirigami.Theme.fixedWidthFont.family
            opacity: 0.8
        }

        InlineMessage {
            Layout.fillWidth: true
            visible: (page.info.doc_from || "").length > 0
            type: Kirigami.MessageType.Information
            text: Helpers.richText(qsTr("The documentation of %1, which this is an alias of.").arg(page.info.doc_from || ""))
        }

        Controls.Label {
            Layout.fillWidth: true
            visible: page.info.known === true && (page.info.blocks || []).length === 0
            text: qsTr("This function has no documentation comment.")
            opacity: 0.75
        }

        DocBlocks {
            Layout.fillWidth: true
            app: page.app
            blocks: page.info.blocks || []

            onLinkActivated: link => page.openLink(link)
        }

        SectionHeading {
            visible: page.aliases.length > 0
            text: qsTr("Aliases")
        }

        Flow {
            Layout.fillWidth: true
            visible: page.aliases.length > 0
            spacing: Kirigami.Units.smallSpacing

            Repeater {
                model: page.aliases

                // A Breeze button that is a delegate itself logs a TypeError when the list changes.
                delegate: Row {
                    id: alias

                    required property string modelData

                    Controls.Button {
                        text: alias.modelData
                        font.family: Kirigami.Theme.fixedWidthFont.family
                        flat: true

                        onClicked: page.app.showFunction(alias.modelData)

                        icon {
                            name: "code-function"
                            width: Kirigami.Units.iconSizes.sizeForLabels
                            height: Kirigami.Units.iconSizes.sizeForLabels
                        }
                    }
                }
            }
        }

        SourceSection {
            Layout.fillWidth: true
            app: page.app
            info: page.info
        }
    }
}
