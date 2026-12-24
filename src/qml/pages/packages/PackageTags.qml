pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/kinds.js" as Kinds

Flow {
    id: tags

    required property bool installed
    required property string pkgState

    visible: tags.installed || tags.pkgState !== ""
    spacing: Kirigami.Units.smallSpacing

    Tag {
        visible: tags.installed
        text: qsTr("installed")
        tone: "positive"
    }

    Tag {
        visible: tags.pkgState === Kinds.stagedManaged
        text: qsTr("added by DrakeFlake")
        tone: "positive"
    }

    Tag {
        visible: tags.pkgState === Kinds.stagedAdd
        text: qsTr("will be added")
        tone: "warning"
    }

    Tag {
        visible: tags.pkgState === Kinds.stagedRemove
        text: qsTr("will be removed")
        tone: "negative"
    }
}
