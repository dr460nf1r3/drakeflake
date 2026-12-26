pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"
import "../../main/helpers.js" as Helpers
import "places.js" as Places

Controls.ItemDelegate {
    id: tile

    required property int index
    required property var modelData
    required property var packages
    required property var changes
    readonly property real gap: Math.round(Kirigami.Units.smallSpacing / 2)

    hoverEnabled: true
    padding: Kirigami.Units.largeSpacing
    topInset: tile.gap
    bottomInset: tile.gap
    leftInset: tile.gap
    rightInset: tile.gap
    down: false
    highlighted: false
    Accessible.name: tile.modelData.name
    Accessible.description: tile.modelData.summary
    Controls.ToolTip.visible: tile.hovered && summary.truncated
    Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
    Controls.ToolTip.text: Helpers.richText(tile.modelData.summary)

    background: SelectionBackground {
        selected: tile.GridView.isCurrentItem
        hovered: tile.hovered
        focused: tile.GridView.isCurrentItem && tile.GridView.view.activeFocus
    }
    contentItem: RowLayout {
        spacing: Kirigami.Units.largeSpacing

        AppIcon {
            Layout.alignment: Qt.AlignVCenter
            themeName: tile.modelData.theme_icon
            source: tile.modelData.icon
        }

        ColumnLayout {
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignVCenter
            spacing: 0

            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Controls.Label {
                    objectName: "appName"
                    Layout.fillWidth: true
                    text: tile.modelData.name
                    textFormat: Text.PlainText
                    font.bold: true
                    elide: Text.ElideRight
                }

                PackageTags {
                    id: tags

                    objectName: "appTags"
                    Layout.preferredWidth: Math.min(tile.width / 2, tags.naturalWidth)
                    changes: tile.changes
                    attr: tile.modelData.attr
                    installed: {
                        void tile.packages.revision;
                        return tile.packages.details(tile.modelData.attr).installed;
                    }
                    pkgState: {
                        void tile.changes.revision;
                        return tile.changes.package_state(tile.modelData.attr);
                    }
                    users: {
                        void tile.changes.revision;
                        return Places.userScopes(tile.changes, tile.modelData.attr);
                    }
                }
            }

            Controls.Label {
                id: summary

                objectName: "appSummary"
                Layout.fillWidth: true
                text: tile.modelData.summary
                textFormat: Text.PlainText
                opacity: 0.75
                elide: Text.ElideRight
                wrapMode: Text.Wrap
                maximumLineCount: 2
            }
        }
    }
}
