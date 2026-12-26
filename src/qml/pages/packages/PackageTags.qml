pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/kinds.js" as Kinds
import "places.js" as Places

Flow {
    id: tags

    required property bool installed
    required property string pkgState
    // The users the package is staged or saved for.
    property var users: []
    property var changes: null
    property string attr: ""
    readonly property string shownState: tags.pkgState || (tags.users[0]?.state ?? "")
    readonly property string customised: {
        void tags.changes?.revision;
        return tags.changes?.customised(tags.attr) ?? "";
    }

    // A tag is as wide as its parent allows, so a row that asks the tags for their width gets none.
    readonly property real naturalWidth: Math.max(0, Array.from(tags.visibleChildren).reduce((sum, child) => sum + child.implicitWidth + tags.spacing, -tags.spacing))

    visible: tags.installed || tags.shownState !== "" || tags.customised !== ""
    spacing: Kirigami.Units.smallSpacing

    Tag {
        visible: tags.installed
        text: qsTr("installed")
        tone: "positive"
    }

    Tag {
        visible: tags.shownState === Kinds.stagedManaged
        text: qsTr("added by DrakeFlake")
        tone: "positive"
    }

    Tag {
        visible: tags.shownState === Kinds.stagedAdd
        text: qsTr("will be added")
        tone: "warning"
    }

    Tag {
        visible: tags.shownState === Kinds.stagedRemove
        text: qsTr("will be removed")
        tone: "negative"
    }

    Repeater {
        model: tags.users

        delegate: Tag {
            required property var modelData

            objectName: "userTag"
            text: Places.tagLabel(modelData.name, modelData.state === Kinds.stagedRemove)
            tone: "info"
        }
    }

    Tag {
        objectName: "packageCustomised"
        visible: tags.customised !== ""
        text: tags.customised === "overlay" ? qsTr("customised everywhere") : qsTr("customised")
        tone: "info"
    }
}
