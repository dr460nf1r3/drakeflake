pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

ColumnLayout {
    id: footer

    required property var catalog
    readonly property real built: Date.parse(footer.catalog.built)
    readonly property int oldAfterDays: 14
    readonly property string hint: {
        if (footer.catalog.downloading)
            return qsTr("Downloading the list of apps…");
        if (footer.catalog.newer)
            return qsTr("There is a newer list of apps (about 19 MB).");
        return Helpers.ageInDays(footer.built / 1000) >= footer.oldAfterDays ? qsTr("Newer apps are missing.") : "";
    }

    spacing: 0

    Kirigami.Separator {
        Layout.fillWidth: true
    }

    Flow {
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.smallSpacing
        Layout.leftMargin: Kirigami.Units.largeSpacing
        spacing: Kirigami.Units.smallSpacing

        Controls.Label {
            objectName: "appListDate"
            height: Math.max(implicitHeight, refresh.height)
            verticalAlignment: Text.AlignVCenter
            visible: !isNaN(footer.built)
            opacity: 0.75
            font: Kirigami.Theme.smallFont
            textFormat: Text.PlainText
            text: qsTr("List of %1").arg(new Date(footer.built).toLocaleDateString(Qt.locale(), Locale.ShortFormat))
        }

        LabelButton {
            id: refresh

            objectName: "appsRefresh"
            enabled: !footer.catalog.downloading
            text: qsTr("Download Newest List")
            icon.name: "download"

            onClicked: footer.catalog.download()
        }

        Controls.Label {
            objectName: "appListHint"
            width: Math.min(implicitWidth, parent.width)
            height: Math.max(implicitHeight, refresh.height)
            verticalAlignment: Text.AlignVCenter
            wrapMode: Text.Wrap
            font: Kirigami.Theme.smallFont
            textFormat: Text.PlainText
            text: footer.hint
        }
    }
}
