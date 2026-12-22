pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

import "../../components"

ColumnLayout {
    id: docs

    required property var app
    required property var blocks

    signal linkActivated(string link)

    spacing: Kirigami.Units.largeSpacing

    Repeater {
        model: docs.blocks

        delegate: Loader {
            id: block

            required property var modelData

            Layout.fillWidth: true
            Layout.topMargin: block.modelData.kind === "heading" && block.modelData.level <= 1 ? Kirigami.Units.largeSpacing : 0
            sourceComponent: {
                switch (block.modelData.kind) {
                case "heading":
                    return heading;
                case "code":
                    return code;
                default:
                    return paragraph;
                }
            }

            Component {
                id: heading

                Kirigami.Heading {
                    level: Math.min(5, (block.modelData.level || 1) + 2)
                    text: docs.app.docText(block.modelData.text)
                    textFormat: Text.MarkdownText
                    wrapMode: Text.Wrap
                }
            }

            Component {
                id: paragraph

                Controls.Label {
                    id: label

                    text: docs.app.docText(block.modelData.text)
                    textFormat: Text.MarkdownText
                    wrapMode: Text.Wrap

                    onLinkActivated: link => docs.linkActivated(link)

                    HoverHandler {
                        cursorShape: label.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor
                    }
                }
            }

            Component {
                id: code

                CodeBlock {
                    text: block.modelData.text
                    highlightNix: ["nix", "nix-repl", ""].includes(block.modelData.language || "")
                    themeName: docs.app.highlightTheme
                }
            }
        }
    }
}
