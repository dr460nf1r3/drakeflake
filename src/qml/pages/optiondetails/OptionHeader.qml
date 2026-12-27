pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "../../main/kinds.js" as Kinds
import "../entries/open.js" as Entries

ColumnLayout {
    id: header

    required property var app
    required property Kirigami.Page owner
    required property var options
    required property string optionName
    required property var info
    required property string stagedState
    required property var stagedSettings
    required property string specialisation
    readonly property string homeUser: Helpers.homeUserOf(header.app, header.optionName)
    readonly property string entryParent: {
        void header.options.revision;
        return header.options.entry_parent(header.optionName);
    }

    spacing: Kirigami.Units.largeSpacing

    SettingText {
        id: settingText
    }

    PageName {
        objectName: "fullName"
        Layout.fillWidth: true
        owner: header.owner
    }

    Flow {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        Tag {
            objectName: "homeUser"
            visible: text.length > 0
            text: header.homeUser.length > 0 ? qsTr("for user %1").arg(header.homeUser) : ""
            tone: "info"
        }

        Tag {
            text: header.info.type || ""
        }

        Tag {
            visible: header.info.readOnly === true
            text: qsTr("read-only")
        }

        Tag {
            visible: header.info.templated === true && /[<*]/.test(header.optionName)
            text: qsTr("template")
        }

        Tag {
            visible: (header.info.userFiles || []).length > 0
            text: qsTr("set in your configuration")
            tone: "positive"
        }

        Tag {
            visible: header.stagedState === Kinds.stagedManaged
            text: qsTr("managed")
            term: "managed"
            tone: "positive"
        }

        Tag {
            visible: header.stagedState === Kinds.stagedSet
            text: qsTr("staged")
            term: "staged"
            tone: "warning"
        }

        Tag {
            id: settingsTag

            visible: settingsTag.text.length > 0
            text: header.stagedSettings.mode ? settingText.summary(header.stagedSettings.priority, header.stagedSettings.mode, header.stagedSettings.host, header.specialisation) : ""
            tone: "info"
        }

        Tag {
            visible: header.stagedState === Kinds.stagedReset
            text: qsTr("staged reset")
            tone: "warning"
        }
    }

    LabelButton {
        objectName: "editEntries"
        visible: header.entryParent.length > 0
        text: qsTr("Edit Entries…")
        icon.name: "document-edit"

        onClicked: Entries.showEntries(header.app, header.options, header.optionName, null)
    }

    Controls.Label {
        id: description

        Layout.fillWidth: true
        text: header.app.docText(header.info.description || "")
        textFormat: Text.MarkdownText
        wrapMode: Text.Wrap

        onLinkActivated: link => header.app.openExternal(link)

        HoverHandler {
            cursorShape: description.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor
        }
    }
}
