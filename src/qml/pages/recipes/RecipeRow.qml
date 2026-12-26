pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "words.js" as Words

Controls.ItemDelegate {
    id: row

    required property var modelData
    readonly property string reason: row.modelData.missing ? Words.reason(row.modelData.missing) : ""

    objectName: "recipe_" + row.modelData.id
    width: ListView.view ? ListView.view.width : implicitWidth
    text: Words.translate(row.modelData.title)
    Accessible.description: details.text

    contentItem: RowLayout {
        spacing: Kirigami.Units.largeSpacing

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 0

            Controls.Label {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                textFormat: Text.PlainText
                text: row.text
            }

            Controls.Label {
                id: details

                objectName: "recipeDetails"
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                textFormat: Text.PlainText
                font: Kirigami.Theme.smallFont
                opacity: 0.75
                text: row.reason.length > 0 ? row.reason : Words.translate(row.modelData.summary)
            }
        }

        Tag {
            visible: row.modelData.used
            tone: "positive"
            text: qsTr("set up")
        }
    }
}
