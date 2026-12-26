pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers

ColumnLayout {
    id: about

    required property var details
    readonly property string summary: about.details.appInfo.summary || about.details.meta.description || ""

    // Many packages repeat their one line as the long text, and the header shows it already.
    function added(text: string): string {
        return text.trim().replace(/\.$/, "") === about.summary.trim().replace(/\.$/, "") ? "" : text;
    }

    spacing: Kirigami.Units.largeSpacing

    RowLayout {
        id: loadingRow

        Layout.fillWidth: true
        visible: about.details.info.state === "loading" || about.details.info.state === "unknown"

        Controls.BusyIndicator {
            running: loadingRow.visible
            Layout.preferredWidth: Kirigami.Units.iconSizes.sizeForLabels
            Layout.preferredHeight: Kirigami.Units.iconSizes.sizeForLabels
        }

        Controls.Label {
            text: qsTr("Reading package details…")
            opacity: 0.75
        }
    }

    Kirigami.InlineMessage {
        Layout.fillWidth: true
        visible: about.details.info.state === "error"
        type: Kirigami.MessageType.Warning
        text: Helpers.richText(about.details.info.error || "")
    }

    Controls.Label {
        id: appDescription

        objectName: "appDescription"
        Layout.fillWidth: true
        visible: appDescription.text.length > 0
        text: about.added(about.details.appInfo.description || "")
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
    }

    Controls.Label {
        id: longDescription

        Layout.fillWidth: true
        visible: longDescription.text.length > 0 && !about.details.appInfo.description
        text: about.details.app.docText(about.added(about.details.meta.longDescription || ""))
        textFormat: Text.MarkdownText
        wrapMode: Text.Wrap

        onLinkActivated: link => about.details.app.openExternal(link)
    }

    PackageFacts {
        Layout.fillWidth: true
        visible: about.details.info.state === "ready"
        app: about.details.app
        meta: about.details.meta
    }
}
