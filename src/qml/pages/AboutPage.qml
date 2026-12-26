pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../components"
import "../main/helpers.js" as Helpers

Kirigami.ScrollablePage {
    id: page

    required property var app

    title: qsTr("About")

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Logo {
                Layout.preferredWidth: Kirigami.Units.iconSizes.huge
                Layout.preferredHeight: Kirigami.Units.iconSizes.huge
                Layout.alignment: Qt.AlignTop
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Kirigami.Heading {
                    level: 1
                    text: qsTr("DrakeFlake")
                }

                Controls.Label {
                    textFormat: Text.PlainText
                    font.italic: true
                    text: qsTr("NixOS, tamed.")
                }

                Controls.Label {
                    opacity: 0.75
                    textFormat: Text.PlainText
                    text: qsTr("Version %1").arg(page.app.settingsModel.version)
                }

                Controls.Label {
                    objectName: "aboutLicense"
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                    opacity: 0.75
                    textFormat: Text.PlainText
                    text: qsTr("By %1. Free software under the GNU General Public License, version 3 or later.").arg("dr460nf1r3")
                }

                Controls.Label {
                    Layout.fillWidth: true
                    Layout.maximumWidth: Kirigami.Units.gridUnit * 45
                    wrapMode: Text.Wrap
                    textFormat: Text.PlainText
                    text: qsTr("Search and change the NixOS options, Home Manager settings and packages of your system flake, and keep its inputs up to date. Changes are checked against the option types and written to generated files your configuration imports. The files you wrote change only when you ask for it. Works with flakes that define nixosConfigurations, darwinConfigurations or homeConfigurations.")
                }
            }
        }

        SectionHeading {
            text: qsTr("Links")
        }

        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            Repeater {
                model: [
                    {
                        text: qsTr("Online Documentation"),
                        icon: "help-contents",
                        url: Helpers.handbookUrl()
                    },
                    {
                        text: qsTr("Source Code"),
                        icon: "code-context",
                        url: "https://github.com/dr460nf1r3/drakeflake"
                    },
                    {
                        text: qsTr("Issues"),
                        icon: "dialog-messages",
                        url: "https://github.com/dr460nf1r3/drakeflake/issues"
                    },
                    {
                        text: qsTr("License"),
                        icon: "documentinfo",
                        url: "https://github.com/dr460nf1r3/drakeflake/blob/main/LICENSE"
                    }
                ]

                delegate: Controls.Button {
                    id: link

                    required property var modelData

                    text: link.modelData.text
                    Controls.ToolTip.visible: link.hovered || link.visualFocus
                    Controls.ToolTip.delay: Kirigami.Units.toolTipDelay
                    Controls.ToolTip.text: link.modelData.url

                    onClicked: page.app.openExternal(link.modelData.url)

                    icon {
                        name: link.modelData.icon
                        width: Kirigami.Units.iconSizes.sizeForLabels
                        height: Kirigami.Units.iconSizes.sizeForLabels
                    }
                }
            }
        }
    }
}
