pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "places.js" as Places

RowLayout {
    id: header

    required property var details
    readonly property var meta: header.details.meta
    readonly property var appInfo: header.details.appInfo
    readonly property var summary: header.details.info.summary ?? null

    spacing: Kirigami.Units.largeSpacing

    AppIcon {
        Layout.alignment: Qt.AlignTop
        themeName: header.appInfo.theme_icon || ""
        source: header.appInfo.icon || ""
    }

    ColumnLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        Controls.Label {
            objectName: "packageSummary"
            Layout.fillWidth: true
            visible: text.length > 0
            text: header.appInfo.summary || header.meta.description || header.summary?.description || ""
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
        }

        Controls.Label {
            objectName: "packageFacts"
            Layout.fillWidth: true
            visible: text.length > 0
            text: {
                // The title is the attribute itself when the app has no name.
                const attr = header.appInfo.name ? header.details.attr : "";
                return [attr, header.meta.version || header.summary?.version].filter(part => !!part).join(" · ");
            }
            textFormat: Text.PlainText
            wrapMode: Text.WrapAtWordBoundaryOrAnywhere
            opacity: 0.75
        }

        PackageTags {
            Layout.fillWidth: true
            visible: true
            installed: header.details.info.installed === true
            pkgState: header.details.pkgState
            changes: header.details.changes
            attr: header.details.attr

            Tag {
                objectName: "packageSource"
                visible: header.details.source.length > 0
                text: qsTr("from %1").arg(header.details.source)
                tone: "warning"
            }

            Repeater {
                model: header.details.scopes.filter(scope => scope.name !== header.details.specialisation)

                delegate: Tag {
                    required property var modelData

                    objectName: "packageScope"
                    text: Places.tagLabel(modelData.name, modelData.state === "remove")
                    tone: "info"
                }
            }

            Tag {
                visible: header.meta.unfree === true
                text: qsTr("unfree")
                tone: "warning"
            }

            Tag {
                visible: header.meta.broken === true
                text: qsTr("marked broken")
                tone: "negative"
            }
        }
    }
}
