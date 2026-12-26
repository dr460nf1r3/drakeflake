pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../main/helpers.js" as Helpers
import "places.js" as Places

Controls.ItemDelegate {
    id: tile

    required property int index
    required property var modelData
    required property var packages
    required property var changes
    readonly property bool cut: name.truncated || summary.truncated

    hoverEnabled: true
    down: false
    highlighted: false
    topInset: Kirigami.Units.smallSpacing
    bottomInset: Kirigami.Units.smallSpacing
    leftInset: Kirigami.Units.smallSpacing
    rightInset: Kirigami.Units.smallSpacing
    topPadding: tile.topInset + Kirigami.Units.largeSpacing
    bottomPadding: tile.bottomInset + Kirigami.Units.largeSpacing
    leftPadding: tile.leftInset + Kirigami.Units.largeSpacing
    rightPadding: tile.rightInset + Kirigami.Units.largeSpacing
    Accessible.name: tile.modelData.name
    Accessible.description: tile.modelData.summary
    Controls.ToolTip.visible: tile.hovered && tile.cut
    Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
    Controls.ToolTip.text: tile.cut ? Helpers.richLines([tile.modelData.name, tile.modelData.summary]) : ""

    background: AppTileBackground {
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
            objectName: "appTexts"
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignVCenter
            spacing: 0

            Controls.Label {
                id: name

                objectName: "appName"
                Layout.fillWidth: true
                text: tile.modelData.name
                textFormat: Text.PlainText
                font.bold: true
                elide: Text.ElideRight
            }

            Controls.Label {
                id: summary

                objectName: "appSummary"
                Layout.fillWidth: true
                visible: text.length > 0
                text: tile.modelData.summary
                textFormat: Text.PlainText
                font: Kirigami.Theme.smallFont
                opacity: 0.75
                wrapMode: Text.Wrap
                elide: Text.ElideRight
                maximumLineCount: 2
            }

            PackageTags {
                id: tags

                objectName: "appTags"
                Layout.fillWidth: true
                Layout.topMargin: Kirigami.Units.smallSpacing
                // The cards are equally high, so there is one row of tags.
                Layout.preferredHeight: Math.max(0, ...Array.from(tags.visibleChildren).map(tag => tag.implicitHeight))
                clip: true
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
    }
}
