pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami

import "../../components"

Flow {
    id: part

    required property string name
    required property string version
    required property string output
    default property alias tags: part.data

    spacing: Kirigami.Units.smallSpacing

    Controls.Label {
        objectName: "dependencyName"
        width: Math.min(implicitWidth, parent.width)
        textFormat: Text.PlainText
        text: part.name
        elide: Text.ElideRight

        font {
            family: Kirigami.Theme.fixedWidthFont.family
            bold: true
        }
    }

    Controls.Label {
        width: Math.min(implicitWidth, parent.width)
        visible: text.length > 0
        textFormat: Text.PlainText
        text: part.version
        elide: Text.ElideRight
        opacity: 0.75
    }

    Tag {
        visible: part.output.length > 0
        text: part.output
    }
}
