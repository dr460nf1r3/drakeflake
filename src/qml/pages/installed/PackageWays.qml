pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

// The way from a package to what needs it, above the rows of its tree.
ColumnLayout {
    id: ways

    required property DependencyTree tree

    spacing: Kirigami.Units.largeSpacing

    PageLoad {
        owner: ways
        running: ways.tree.app.systemModel.running

        onLoad: ways.tree.installed.load()
    }

    DependencyControls {
        Layout.fillWidth: true
        tree: ways.tree
    }

    Controls.Label {
        objectName: "dependencyMatchCount"
        Layout.fillWidth: true
        visible: ways.tree.found !== null
        opacity: 0.75
        text: ways.tree.matchText
    }

    DependencyPlaceholder {
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.gridUnit * 2
        tree: ways.tree
    }
}
