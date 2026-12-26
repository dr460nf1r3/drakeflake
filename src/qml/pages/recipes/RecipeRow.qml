pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "words.js" as Words

Controls.ItemDelegate {
    id: row

    required property int index
    required property string recipeId
    // Null while a reload has dropped the recipe and the row is not gone yet.
    required property var recipe
    readonly property string reason: row.recipe?.missing ? Words.reason(row.recipe.missing) : ""

    objectName: "recipe_" + row.recipeId
    width: ListView.view ? ListView.view.width : implicitWidth
    text: Words.translate(row.recipe?.title ?? "")
    // A full highlight inverts the text colour. Mark selection subtly instead.
    highlighted: false
    Accessible.description: details.text

    background: SelectionBackground {
        selected: row.ListView.isCurrentItem
        hovered: row.hovered
        focused: row.visualFocus
    }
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
                text: row.reason.length > 0 ? row.reason : Words.translate(row.recipe?.summary ?? "")
            }
        }

        Tag {
            objectName: "recipeTag"
            visible: row.recipe?.used ?? false
            tone: row.recipe?.saved ? "positive" : "warning"
            text: row.recipe?.saved ? qsTr("set up") : qsTr("staged")
        }

        Kirigami.Icon {
            source: "go-next"
            Layout.preferredWidth: Kirigami.Units.iconSizes.small
            Layout.preferredHeight: Kirigami.Units.iconSizes.small
            opacity: 0.5
        }
    }
}
