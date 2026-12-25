pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../ownfiles/open.js" as OwnFiles

ColumnLayout {
    id: actions

    required property var details
    readonly property var app: actions.details.app
    readonly property var adoption: actions.app.checkupModel?.own_files.adoption ?? null
    readonly property var drafts: actions.app.unstagedDrafts

    // A draft goes away without this page when its value is written to a file.
    function forgetWrittenDraft(): void {
        if (actions.details.dirty && !actions.drafts[actions.details.draftKey()])
            actions.details.resetEditor();
    }

    visible: actions.details.editable && actions.details.specialisation.length === 0 && actions.details.stagedState.length === 0 && actions.adoption?.option === actions.details.optionName
    spacing: Kirigami.Units.smallSpacing

    // Later, since the page drops a draft that it moves to another scope first.
    onDraftsChanged: Qt.callLater(actions.forgetWrittenDraft)

    LabelButton {
        objectName: "adoptSetting"
        enabled: actions.adoption?.refusal === ""
        text: qsTr("Let DrakeFlake Manage It…")
        icon.name: "document-open"

        onClicked: OwnFiles.adopt(actions.app)
    }

    Controls.Label {
        objectName: "adoptRefusal"
        Layout.fillWidth: true
        visible: text.length > 0
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        opacity: 0.75
        font: Kirigami.Theme.smallFont
        text: actions.adoption?.refusal ?? ""
    }
}
