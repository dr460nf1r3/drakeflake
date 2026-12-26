pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../main/related.js" as Related

// The options and recipes that fit a search in the user's own words, above the matches of the words themselves.
Column {
    id: related

    required property var app
    required property var options
    required property string query
    property string unfoldedQuery: ""
    readonly property var hits: {
        void related.options.revision;
        return Related.find(related.app, related.options, related.query);
    }
    readonly property bool folded: Related.isFolded(related.query) && related.unfoldedQuery !== related.query

    visible: related.hits.length > 0
    height: related.visible ? related.implicitHeight : 0

    LabelButton {
        objectName: "unfoldRelated"
        visible: related.folded
        flat: true
        text: Related.foldedText(related.hits.length)
        icon.name: "arrow-down"

        onClicked: related.unfoldedQuery = related.query
    }

    SectionHeading {
        objectName: "relatedHeading"
        visible: !related.folded
        leftPadding: Kirigami.Units.largeSpacing
        topPadding: Kirigami.Units.largeSpacing
        text: qsTr("By Task")
    }

    Repeater {
        model: related.folded ? [] : related.hits

        delegate: Controls.ItemDelegate {
            id: row

            required property var modelData

            objectName: "relatedHit"
            width: related.width
            highlighted: false
            Accessible.name: Related.title(row.modelData)
            Accessible.description: Related.reason(row.modelData)

            background: SelectionBackground {
                hovered: row.hovered
                focused: row.activeFocus
            }
            contentItem: ColumnLayout {
                spacing: 0

                Controls.Label {
                    Layout.fillWidth: true
                    textFormat: Text.PlainText
                    text: Related.title(row.modelData)
                    font.family: row.modelData.label.length > 0 ? Kirigami.Theme.fixedWidthFont.family : Kirigami.Theme.defaultFont.family
                    font.bold: true
                    wrapMode: row.modelData.label.length > 0 ? Text.WrapAnywhere : Text.Wrap
                }

                Controls.Label {
                    Layout.fillWidth: true
                    textFormat: Text.PlainText
                    text: Related.reason(row.modelData)
                    opacity: 0.75
                    wrapMode: Text.Wrap
                }
            }

            onClicked: Related.open(related.app, related.options, row.modelData)
        }
    }

    Kirigami.Separator {
        width: related.width
    }
}
